//! Protocole client <-> serveur. Messages binaires (postcard) transportés dans des
//! trames WebSocket binaires : même transport en natif, sur mobile et plus tard
//! sur le web.

use serde::{Deserialize, Serialize};

use crate::ids::{PlayerId, PlayerSecret, SessionId, WorldId};
use crate::Pos;

/// Incrémenter à chaque changement incompatible du protocole.
pub const PROTOCOL_VERSION: u32 = 1;
/// Port WebSocket par défaut.
pub const DEFAULT_PORT: u16 = 7878;
/// Port UDP de découverte LAN.
pub const DISCOVERY_PORT: u16 = 7879;
/// Préfixe des paquets de découverte LAN.
pub const DISCOVERY_MAGIC: &[u8; 8] = b"NEONFRG1";
/// Fréquence d'envoi des états (Hz).
pub const TICK_HZ: u32 = 15;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ClientMsg {
    Hello {
        version: u32,
        secret: PlayerSecret,
        name: String,
    },
    /// Position courante du joueur (mouvement autoritaire côté client pour
    /// l'instant ; le serveur borne la vitesse).
    State { pos: Pos, heading: f32 },
    Ping(u64),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorldInfo {
    pub id: WorldId,
    pub name: String,
    pub seed: u64,
    /// Rayon du monde jouable.
    pub radius: f32,
}

/// Structure unique qui marque le point d'apparition originel d'un joueur.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Monument {
    pub owner: PlayerId,
    pub owner_name: String,
    pub pos: Pos,
    /// Graine de la forme : rend chaque monument unique.
    pub seed: u64,
    /// Horodatage (secondes UNIX) de la création.
    pub created_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PlayerSnapshot {
    pub session: SessionId,
    pub id: PlayerId,
    pub name: String,
    pub pos: Pos,
    pub heading: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ServerMsg {
    Welcome {
        world: WorldInfo,
        session: SessionId,
        you: PlayerId,
        pos: Pos,
        /// Vrai si le joueur vient d'arriver pour la première fois dans ce monde.
        first_visit: bool,
    },
    Rejected(String),
    /// Liste complète des monuments (à l'arrivée).
    Monuments(Vec<Monument>),
    MonumentAdded(Monument),
    /// États des joueurs connectés.
    Players(Vec<PlayerSnapshot>),
    /// Le serveur a refusé un déplacement : position faisant foi.
    Correction { pos: Pos },
    Pong(u64),
}

pub fn encode<T: Serialize>(msg: &T) -> Vec<u8> {
    postcard::to_stdvec(msg).expect("sérialisation du message")
}

pub fn decode<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Option<T> {
    postcard::from_bytes(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let m = ClientMsg::Hello {
            version: PROTOCOL_VERSION,
            secret: PlayerSecret(42),
            name: "x".into(),
        };
        let b = encode(&m);
        let back: ClientMsg = decode(&b).unwrap();
        assert!(matches!(back, ClientMsg::Hello { version: PROTOCOL_VERSION, .. }));
    }
}
