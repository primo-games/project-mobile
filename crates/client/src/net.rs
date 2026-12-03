//! Connexion au serveur d'instance de monde.
//!
//! Trois modes, un seul chemin réseau :
//! - **Solo** : un serveur embarqué écoute sur 127.0.0.1 (invisible du réseau) ;
//! - **Hôte LAN** : un serveur embarqué écoute sur le réseau local et répond à la
//!   découverte ; les autres téléphones le rejoignent ;
//! - **Distant** : connexion à un serveur dédié (`neon-server`).

use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bevy::prelude::*;
use ewebsock::{WsEvent, WsMessage};
use neon_server::{start_in_background, ServerConfig, ServerHandle};
use neon_shared::ids::{PlayerId, SessionId};
use neon_shared::protocol::{self, ClientMsg, Monument, PlayerSnapshot, ServerMsg, WorldInfo, DEFAULT_PORT, PROTOCOL_VERSION};
use neon_shared::Pos;

use crate::storage::{data_dir, Profile};
use crate::AppState;

#[derive(Clone, Debug, PartialEq)]
pub enum NetMode {
    Solo,
    Host { lan_addr: Option<String> },
    Remote { url: String },
}

impl NetMode {
    pub fn label(&self) -> String {
        match self {
            NetMode::Solo => "Solo".into(),
            NetMode::Host { lan_addr: Some(a) } => format!("Hôte LAN · {a}"),
            NetMode::Host { lan_addr: None } => "Hôte LAN".into(),
            NetMode::Remote { url } => format!("En ligne · {}", url.trim_start_matches("ws://")),
        }
    }
}

/// Connexion active.
#[derive(Resource)]
pub struct Connection {
    sender: ewebsock::WsSender,
    receiver: Mutex<ewebsock::WsReceiver>,
    pub mode: NetMode,
    _server: Option<ServerHandle>,
    pub started_at: f64,
}

impl Connection {
    pub fn send(&mut self, msg: &ClientMsg) {
        self.sender.send(WsMessage::Binary(protocol::encode(msg)));
    }
}

/// État du monde tel que connu du client.
#[derive(Resource, Default)]
pub struct GameWorld {
    pub joined: bool,
    pub info: Option<WorldInfo>,
    pub me: Option<PlayerId>,
    pub session: SessionId,
    pub first_visit: bool,
    pub start_pos: Pos,
    pub monuments: HashMap<PlayerId, Monument>,
    pub players: HashMap<SessionId, PlayerSnapshot>,
    /// Correction de position reçue du serveur.
    pub correction: Option<Pos>,
    pub ping_ms: Option<f32>,
}

impl GameWorld {
    pub fn my_monument(&self) -> Option<&Monument> {
        self.me.and_then(|me| self.monuments.get(&me))
    }
}

/// Message d'erreur / information affiché au menu.
#[derive(Resource, Default)]
pub struct MenuNotice(pub Option<String>);

/// Résultats de la découverte LAN (mis à jour par un thread).
#[derive(Resource, Default, Clone)]
pub struct LanScan {
    pub results: Arc<Mutex<Vec<(SocketAddr, String, u32)>>>,
    pub running: Arc<std::sync::atomic::AtomicBool>,
}

impl LanScan {
    pub fn start(&self) {
        use std::sync::atomic::Ordering;
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }
        let results = self.results.clone();
        let running = self.running.clone();
        std::thread::spawn(move || {
            while running.load(Ordering::SeqCst) {
                let found = neon_server::discovery::probe(Duration::from_millis(900));
                *results.lock().unwrap() =
                    found.into_iter().map(|(a, i)| (a, i.name, i.players)).collect();
                std::thread::sleep(Duration::from_millis(600));
            }
        });
    }

    pub fn stop(&self) {
        self.running.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}

pub struct NetPlugin;

impl Plugin for NetPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameWorld>()
            .init_resource::<MenuNotice>()
            .init_resource::<LanScan>()
            .add_systems(Update, (poll_network, connecting_timeout.run_if(in_state(AppState::Connecting))))
            .add_systems(OnEnter(AppState::Menu), disconnect);
    }
}

/// Ouvre une connexion. `mode` détermine si un serveur embarqué est lancé.
pub fn connect(commands: &mut Commands, profile: &Profile, mode: NetMode, now: f64) -> Result<(), String> {
    let (url, server, mode) = match mode {
        NetMode::Solo => {
            let server = start_in_background(ServerConfig {
                bind: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
                world_name: "Monde solo".into(),
                save_path: Some(data_dir().join("worlds/solo.bin")),
                discoverable: false,
            })
            .map_err(|e| format!("Serveur solo : {e}"))?;
            (format!("ws://127.0.0.1:{}", server.addr.port()), Some(server), NetMode::Solo)
        }
        NetMode::Host { .. } => {
            let cfg = |port| ServerConfig {
                bind: SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)),
                world_name: format!("Monde de {}", profile.name),
                save_path: Some(data_dir().join("worlds/lan.bin")),
                discoverable: true,
            };
            let server = start_in_background(cfg(DEFAULT_PORT))
                .or_else(|_| start_in_background(cfg(0)))
                .map_err(|e| format!("Serveur LAN : {e}"))?;
            let port = server.addr.port();
            let lan = neon_server::discovery::local_ipv4().map(|ip| format!("{ip}:{port}"));
            (format!("ws://127.0.0.1:{port}"), Some(server), NetMode::Host { lan_addr: lan })
        }
        NetMode::Remote { url } => {
            let url = normalize_url(&url);
            (url.clone(), None, NetMode::Remote { url })
        }
    };
    info!("Connexion à {url} ({mode:?})");
    let (sender, receiver) = ewebsock::connect(url, ewebsock::Options::default()).map_err(|e| e.to_string())?;
    commands.insert_resource(Connection {
        sender,
        receiver: Mutex::new(receiver),
        mode,
        _server: server,
        started_at: now,
    });
    commands.insert_resource(GameWorld::default());
    Ok(())
}

/// Accepte « 192.168.1.20 », « 192.168.1.20:7878 » ou « ws://… ».
pub fn normalize_url(input: &str) -> String {
    let s = input.trim();
    let s = s.strip_prefix("ws://").unwrap_or(s);
    if s.starts_with("wss://") {
        return s.to_string();
    }
    if s.contains(':') { format!("ws://{s}") } else { format!("ws://{s}:{DEFAULT_PORT}") }
}

fn disconnect(mut commands: Commands, mut world: ResMut<GameWorld>) {
    // Détruire la connexion arrête aussi le serveur embarqué (et le sauvegarde).
    commands.remove_resource::<Connection>();
    *world = GameWorld::default();
}

fn connecting_timeout(
    time: Res<Time>,
    conn: Option<Res<Connection>>,
    mut notice: ResMut<MenuNotice>,
    mut next: ResMut<NextState<AppState>>,
) {
    if let Some(c) = conn
        && time.elapsed_secs_f64() - c.started_at > 8.0
    {
        notice.0 = Some("Délai de connexion dépassé. Vérifie l'adresse et le Wi-Fi.".into());
        next.set(AppState::Menu);
    }
}

fn poll_network(
    conn: Option<ResMut<Connection>>,
    profile: Res<Profile>,
    mut world: ResMut<GameWorld>,
    mut notice: ResMut<MenuNotice>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
) {
    let Some(mut conn) = conn else { return };
    let mut events = Vec::new();
    {
        let rx = conn.receiver.lock().unwrap();
        while let Some(ev) = rx.try_recv() {
            events.push(ev);
        }
    }
    for ev in events {
        match ev {
            WsEvent::Opened => {
                let hello = ClientMsg::Hello {
                    version: PROTOCOL_VERSION,
                    secret: profile.secret,
                    name: profile.name.clone(),
                };
                conn.send(&hello);
            }
            WsEvent::Message(WsMessage::Binary(bytes)) => {
                let Some(msg) = protocol::decode::<ServerMsg>(&bytes) else { continue };
                handle_msg(msg, &mut world, &mut notice, &mut next);
            }
            WsEvent::Message(_) => {}
            WsEvent::Error(e) => {
                warn!("Erreur réseau : {e}");
                notice.0 = Some(format!("Connexion impossible : {e}"));
                next.set(AppState::Menu);
            }
            WsEvent::Closed => {
                if *state.get() != AppState::Menu {
                    notice.0 = Some("Déconnecté du serveur.".into());
                    next.set(AppState::Menu);
                }
            }
        }
    }
    if world.joined && *state.get() == AppState::Connecting {
        next.set(AppState::InGame);
    }
}

fn handle_msg(msg: ServerMsg, world: &mut GameWorld, notice: &mut MenuNotice, next: &mut NextState<AppState>) {
    match msg {
        ServerMsg::Welcome { world: info, session, you, pos, first_visit } => {
            info!("Bienvenue dans « {} » (session {session}, première visite : {first_visit})", info.name);
            world.joined = true;
            world.info = Some(info);
            world.session = session;
            world.me = Some(you);
            world.start_pos = pos;
            world.first_visit = first_visit;
        }
        ServerMsg::Rejected(reason) => {
            notice.0 = Some(reason);
            next.set(AppState::Menu);
        }
        ServerMsg::Monuments(list) => {
            world.monuments = list.into_iter().map(|m| (m.owner, m)).collect();
        }
        ServerMsg::MonumentAdded(m) => {
            world.monuments.insert(m.owner, m);
        }
        ServerMsg::Players(list) => {
            world.players = list.into_iter().map(|p| (p.session, p)).collect();
        }
        ServerMsg::Correction { pos } => world.correction = Some(pos),
        ServerMsg::Pong(_) => {}
    }
}
