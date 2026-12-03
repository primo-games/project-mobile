//! Génération procédurale déterministe du décor, par chunks.
//! Même graine de monde => même décor, sur tous les clients et serveurs.
//! Ces éléments serviront de base aux gisements de ressources de l'usine.

use crate::rng::{hash_seed, Rng};
use crate::Pos;

pub const CHUNK_SIZE: f32 = 48.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeatureKind {
    /// Petit cristal (futur gisement).
    Crystal,
    /// Bloc / monolithe bas.
    Block,
    /// Anneau posé au sol.
    Ring,
    /// Amas de petites pyramides.
    Shards,
}

#[derive(Clone, Debug)]
pub struct Feature {
    pub pos: Pos,
    pub kind: FeatureKind,
    pub size: f32,
    pub hue: f32,
    pub rotation: f32,
    pub seed: u64,
}

pub fn chunk_of(p: Pos) -> (i32, i32) {
    ((p[0] / CHUNK_SIZE).floor() as i32, (p[1] / CHUNK_SIZE).floor() as i32)
}

/// Biome très simple : une teinte dominante qui varie lentement dans l'espace.
pub fn region_hue(world_seed: u64, p: Pos) -> f32 {
    let s = (world_seed % 360) as f32;
    let a = (p[0] * 0.0021).sin() + (p[1] * 0.0017 + 1.3).cos();
    let b = (p[0] * 0.0007 - p[1] * 0.0011).sin();
    (s + a * 70.0 + b * 110.0).rem_euclid(360.0)
}

pub fn chunk_features(world_seed: u64, cx: i32, cy: i32) -> Vec<Feature> {
    let mut rng = Rng::new(hash_seed(&[world_seed, cx as u32 as u64, cy as u32 as u64]));
    let n = match rng.range_u32(0, 9) {
        0..=2 => 0,
        3..=6 => 1,
        7..=8 => 2,
        _ => 4,
    };
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let pos = [
            (cx as f32 + rng.range_f32(0.1, 0.9)) * CHUNK_SIZE,
            (cy as f32 + rng.range_f32(0.1, 0.9)) * CHUNK_SIZE,
        ];
        let kind = match rng.range_u32(0, 9) {
            0..=3 => FeatureKind::Crystal,
            4..=5 => FeatureKind::Block,
            6..=7 => FeatureKind::Shards,
            _ => FeatureKind::Ring,
        };
        let base_hue = region_hue(world_seed, pos);
        out.push(Feature {
            pos,
            kind,
            size: rng.range_f32(0.7, 1.8),
            hue: (base_hue + rng.range_f32(-25.0, 25.0)).rem_euclid(360.0),
            rotation: rng.range_f32(0.0, std::f32::consts::TAU),
            seed: rng.next_u64(),
        });
    }
    out
}
