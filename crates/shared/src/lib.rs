//! Code partagé entre le serveur et le client : protocole réseau, identités,
//! génération déterministe du monde et règles de placement des spawns.
//!
//! Tout ce qui doit donner le même résultat des deux côtés (ou sur deux serveurs
//! différents, en vue de la fédération de mondes) vit ici.

pub mod ids;
pub mod protocol;
pub mod rng;
pub mod spawn;
pub mod worldgen;

/// Position 2D sur le plan du monde (x, z côté rendu). Volontairement un simple
/// tableau pour ne pas lier le protocole à une version de `glam`.
pub type Pos = [f32; 2];

pub fn dist2(a: Pos, b: Pos) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    dx * dx + dy * dy
}
