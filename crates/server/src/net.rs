//! Couche réseau : WebSocket (binaire, postcard) au-dessus de tokio.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use neon_shared::ids::SessionId;
use neon_shared::protocol::{self, ClientMsg, ServerMsg, PROTOCOL_VERSION, TICK_HZ};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::tungstenite::Message;

use crate::world::World;

#[derive(Clone, Debug)]
pub struct ServerConfig {
    pub bind: SocketAddr,
    pub world_name: String,
    /// Fichier de sauvegarde du monde (aucune persistance si `None`).
    pub save_path: Option<PathBuf>,
    /// Répondre à la découverte LAN.
    pub discoverable: bool,
}

type Outbox = mpsc::UnboundedSender<Vec<u8>>;

struct Shared {
    world: Mutex<World>,
    outboxes: Mutex<HashMap<SessionId, Outbox>>,
    save_path: Option<PathBuf>,
}

impl Shared {
    fn broadcast(&self, msg: &ServerMsg) {
        let bytes = protocol::encode(msg);
        for tx in self.outboxes.lock().unwrap().values() {
            let _ = tx.send(bytes.clone());
        }
    }

    fn save(&self) {
        if let Some(path) = &self.save_path {
            let mut w = self.world.lock().unwrap();
            if w.dirty
                && let Err(e) = w.save(path)
            {
                log::error!("Échec de sauvegarde du monde : {e}");
            }
        }
    }
}

/// Serveur lancé dans son propre thread (mode embarqué : solo / hôte LAN).
/// L'arrêt est demandé quand le handle est détruit ; le monde est alors sauvegardé.
pub struct ServerHandle {
    pub addr: SocketAddr,
    shutdown: watch::Sender<bool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl ServerHandle {
    pub fn stop(mut self) {
        self.stop_inner();
    }

    fn stop_inner(&mut self) {
        let _ = self.shutdown.send(true);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        self.stop_inner();
    }
}

pub fn start_in_background(config: ServerConfig) -> std::io::Result<ServerHandle> {
    // Socket liée de façon synchrone : l'appelant connaît le port tout de suite,
    // même s'il tourne lui-même dans un runtime tokio.
    let std_listener = std::net::TcpListener::bind(config.bind)?;
    std_listener.set_nonblocking(true)?;
    let addr = std_listener.local_addr()?;
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .thread_name("neon-server")
        .build()?;
    let (tx, rx) = watch::channel(false);
    let thread = std::thread::Builder::new().name("neon-server-main".into()).spawn(move || {
        rt.block_on(async move {
            match TcpListener::from_std(std_listener) {
                Ok(listener) => serve(listener, config, rx).await,
                Err(e) => log::error!("Serveur : {e}"),
            }
        });
        rt.shutdown_timeout(Duration::from_millis(500));
    })?;
    Ok(ServerHandle { addr, shutdown: tx, thread: Some(thread) })
}

/// Boucle principale du serveur. Se termine quand `shutdown` passe à `true`.
pub async fn serve(listener: TcpListener, config: ServerConfig, mut shutdown: watch::Receiver<bool>) {
    let world = World::load_or_new(config.save_path.as_deref(), &config.world_name);
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    let shared = Arc::new(Shared {
        world: Mutex::new(world),
        outboxes: Mutex::new(HashMap::new()),
        save_path: config.save_path.clone(),
    });
    shared.save();
    log::info!("Serveur à l'écoute sur {:?}", listener.local_addr());

    let discovery = if config.discoverable {
        let s = shared.clone();
        crate::discovery::start_responder(port, move || {
            let w = s.world.lock().unwrap();
            (w.info.name.clone(), w.online_count() as u32)
        })
    } else {
        None
    };

    // Diffusion périodique des états + sauvegarde.
    let ticker = {
        let shared = shared.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_millis(1000 / TICK_HZ as u64));
            let mut n: u64 = 0;
            loop {
                tick.tick().await;
                n += 1;
                let snap = shared.world.lock().unwrap().snapshot();
                if !snap.is_empty() {
                    shared.broadcast(&ServerMsg::Players(snap));
                }
                if n % (TICK_HZ as u64 * 10) == 0 {
                    shared.save();
                }
            }
        })
    };

    loop {
        tokio::select! {
            res = listener.accept() => {
                match res {
                    Ok((stream, peer)) => {
                        let shared = shared.clone();
                        tokio::spawn(async move {
                            if let Err(e) = handle_client(stream, shared).await {
                                log::debug!("Client {peer} : {e}");
                            }
                        });
                    }
                    Err(e) => log::warn!("accept: {e}"),
                }
            }
            _ = shutdown.changed() => {
                if *shutdown.borrow() { break; }
            }
        }
    }
    ticker.abort();
    if let Some(d) = discovery {
        d.stop();
    }
    shared.save();
    log::info!("Serveur arrêté");
}

async fn handle_client(stream: TcpStream, shared: Arc<Shared>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let _ = stream.set_nodelay(true);
    let ws = tokio_tungstenite::accept_async(stream).await?;
    let (mut sink, mut stream) = ws.split();

    // 1. Poignée de main.
    let hello = tokio::time::timeout(Duration::from_secs(10), stream.next()).await?;
    let Some(Ok(Message::Binary(bytes))) = hello else { return Err("pas de Hello".into()) };
    let Some(ClientMsg::Hello { version, secret, name }) = protocol::decode::<ClientMsg>(&bytes) else {
        return Err("Hello invalide".into());
    };
    if version != PROTOCOL_VERSION {
        let msg = ServerMsg::Rejected(format!(
            "Version incompatible (serveur {PROTOCOL_VERSION}, client {version}). Mets à jour l'application."
        ));
        sink.send(Message::Binary(protocol::encode(&msg).into())).await?;
        return Ok(());
    }

    let (tx, mut rx) = mpsc::unbounded_channel::<Vec<u8>>();
    let (join, info, monuments) = {
        let mut w = shared.world.lock().unwrap();
        let join = w.join(secret, &name);
        (join, w.info.clone(), w.monuments())
    };
    let session = join.session;
    {
        let mut outboxes = shared.outboxes.lock().unwrap();
        if let Some(old) = join.replaced {
            outboxes.remove(&old); // ferme l'ancienne connexion
        }
        outboxes.insert(session, tx.clone());
    }
    let _ = tx.send(protocol::encode(&ServerMsg::Welcome {
        world: info,
        session,
        you: join.player,
        pos: join.pos,
        first_visit: join.first_visit,
    }));
    let _ = tx.send(protocol::encode(&ServerMsg::Monuments(monuments)));
    if let Some(m) = join.new_monument {
        shared.broadcast(&ServerMsg::MonumentAdded(m));
    }
    log::info!("Session {session} ouverte ({name})");

    // 2. Écriture : tout ce qui arrive dans l'outbox part sur la socket.
    let writer = tokio::spawn(async move {
        while let Some(bytes) = rx.recv().await {
            if sink.send(Message::Binary(bytes.into())).await.is_err() {
                break;
            }
        }
        let _ = sink.close().await;
    });

    // 3. Lecture.
    while let Some(msg) = stream.next().await {
        let bytes = match msg {
            Ok(Message::Binary(b)) => b,
            Ok(Message::Close(_)) | Err(_) => break,
            Ok(_) => continue,
        };
        let Some(msg) = protocol::decode::<ClientMsg>(&bytes) else { continue };
        match msg {
            ClientMsg::State { pos, heading } => {
                let mut w = shared.world.lock().unwrap();
                if !w.has_session(session) {
                    break; // remplacée par une connexion plus récente
                }
                if !w.update_state(session, pos, heading)
                    && let Some(p) = w.session_pos(session)
                {
                    // Mouvement refusé : on renvoie la position faisant foi.
                    let _ = tx.send(protocol::encode(&ServerMsg::Correction { pos: p }));
                }
            }
            ClientMsg::Ping(t) => {
                let _ = tx.send(protocol::encode(&ServerMsg::Pong(t)));
            }
            ClientMsg::Hello { .. } => {}
        }
    }

    shared.world.lock().unwrap().leave(session);
    shared.outboxes.lock().unwrap().remove(&session);
    drop(tx);
    let _ = writer.await;
    log::info!("Session {session} fermée");
    Ok(())
}
