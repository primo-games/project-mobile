//! Serveur dédié : fait tourner une instance de monde.
//!
//! Usage : neon-server [--port 7878] [--name "Nom du monde"] [--data ./server-data] [--no-lan]

use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;

use neon_server::net::{serve, ServerConfig};
use neon_shared::protocol::DEFAULT_PORT;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let mut port = std::env::var("NEON_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(DEFAULT_PORT);
    let mut name = std::env::var("NEON_WORLD_NAME").unwrap_or_else(|_| "Monde principal".into());
    let mut data = PathBuf::from(std::env::var("NEON_DATA").unwrap_or_else(|_| "server-data".into()));
    let mut discoverable = true;

    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--port" => port = args.next().and_then(|p| p.parse().ok()).expect("--port <n>"),
            "--name" => name = args.next().expect("--name <nom>"),
            "--data" => data = args.next().map(PathBuf::from).expect("--data <dossier>"),
            "--no-lan" => discoverable = false,
            "-h" | "--help" => {
                println!("neon-server [--port {DEFAULT_PORT}] [--name NOM] [--data DOSSIER] [--no-lan]");
                return;
            }
            other => {
                eprintln!("Argument inconnu : {other}");
                std::process::exit(2);
            }
        }
    }

    let config = ServerConfig {
        bind: SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)),
        world_name: name,
        save_path: Some(data.join("world.bin")),
        discoverable,
    };

    let rt = tokio::runtime::Runtime::new().expect("runtime tokio");
    rt.block_on(async move {
        let listener = tokio::net::TcpListener::bind(config.bind).await.expect("bind");
        if let Some(ip) = neon_server::discovery::local_ipv4() {
            log::info!("Adresse LAN : {ip}:{port}");
        }
        let (tx, rx) = tokio::sync::watch::channel(false);
        tokio::spawn(async move {
            let _ = tokio::signal::ctrl_c().await;
            let _ = tx.send(true);
        });
        serve(listener, config, rx).await;
    });
}
