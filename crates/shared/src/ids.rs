//! Identités.
//!
//! Un joueur possède un *secret* (généré une fois sur son appareil et jamais
//! affiché) et un identifiant public dérivé de ce secret. L'identifiant public est
//! global : il ne dépend d'aucun monde. C'est la base qui permettra plus tard de
//! voyager entre mondes de serveurs différents (fédération) en gardant son identité.
//! À terme le secret deviendra une paire de clés (signature) ; le format actuel
//! est volontairement minimal.

use serde::{Deserialize, Serialize};

use crate::rng::{hash_seed, mix64};

/// Secret local du joueur. Sert d'authentification simple auprès d'un serveur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlayerSecret(pub u128);

/// Identifiant public, stable, global (inter-mondes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PlayerId(pub u64);

/// Identifiant d'une instance de monde. Unique entre serveurs (aléatoire 64 bits),
/// pour pouvoir un jour référencer un monde distant (portails, fédération).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorldId(pub u64);

/// Identifiant de session réseau (valable le temps d'une connexion).
pub type SessionId = u32;

impl PlayerSecret {
    pub fn public_id(&self) -> PlayerId {
        let lo = self.0 as u64;
        let hi = (self.0 >> 64) as u64;
        PlayerId(hash_seed(&[lo, hi, 0x1D]))
    }
}

impl PlayerId {
    /// Teinte (0..360) propre au joueur : sa couleur dans tous les mondes.
    pub fn hue(&self) -> f32 {
        (mix64(self.0 ^ 0xC010) % 3600) as f32 / 10.0
    }

    /// Nom par défaut lisible, ex. « Pilote-7F3A ».
    pub fn default_name(&self) -> String {
        format!("Pilote-{:04X}", (self.0 >> 48) as u16)
    }

    pub fn short(&self) -> String {
        format!("{:016x}", self.0)
    }
}
