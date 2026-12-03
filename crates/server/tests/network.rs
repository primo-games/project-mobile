//! Test de bout en bout : serveur réel + deux clients WebSocket.

use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use neon_server::{start_in_background, ServerConfig};
use neon_shared::ids::PlayerSecret;
use neon_shared::protocol::{self, ClientMsg, ServerMsg, PROTOCOL_VERSION};
use tokio_tungstenite::tungstenite::Message;

async fn join(url: &str, secret: u128) -> (impl Sized, Vec<ServerMsg>) {
    let (mut ws, _) = tokio_tungstenite::connect_async(url).await.unwrap();
    let hello = ClientMsg::Hello { version: PROTOCOL_VERSION, secret: PlayerSecret(secret), name: format!("P{secret}") };
    ws.send(Message::Binary(protocol::encode(&hello).into())).await.unwrap();
    let mut msgs = Vec::new();
    while msgs.len() < 2 {
        let m = tokio::time::timeout(Duration::from_secs(5), ws.next()).await.unwrap().unwrap().unwrap();
        if let Message::Binary(b) = m {
            msgs.push(protocol::decode::<ServerMsg>(&b).unwrap());
        }
    }
    (ws, msgs)
}

#[tokio::test]
async fn two_players_get_distinct_monuments() {
    let server = start_in_background(ServerConfig {
        bind: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
        world_name: "test".into(),
        save_path: None,
        discoverable: false,
    })
    .unwrap();
    let url = format!("ws://{}", server.addr);

    let (_a, msgs_a) = join(&url, 1).await;
    assert!(matches!(msgs_a[0], ServerMsg::Welcome { first_visit: true, .. }));
    let (_b, msgs_b) = join(&url, 2).await;
    let ServerMsg::Monuments(list) = &msgs_b[1] else { panic!("monuments attendus") };
    assert_eq!(list.len(), 2, "B voit le monument de A et le sien");
    assert_ne!(list[0].pos, list[1].pos);
    assert_ne!(list[0].seed, list[1].seed);
    server.stop();
}
