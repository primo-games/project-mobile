//! Serveur d'instance de monde.
//!
//! Un serveur fait tourner **une** instance de monde. Le même code tourne :
//! - en serveur dédié (`neon-server`),
//! - embarqué dans le client pour le mode solo (écoute sur 127.0.0.1 seulement),
//! - embarqué dans le client pour héberger une partie en réseau local.
//!
//! Le client passe donc toujours par le même chemin réseau, solo compris.

pub mod discovery;
pub mod net;
pub mod world;

pub use net::{start_in_background, ServerConfig, ServerHandle};
