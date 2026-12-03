//! Choix du point d'apparition d'un nouveau joueur.
//!
//! Règle : on apparaît à une distance aléatoire (entre `MIN_DIST` et `MAX_DIST`)
//! d'un « ancrage » tiré au hasard — un joueur connecté de préférence, sinon un
//! monument existant, sinon le centre du monde — sans jamais être trop près d'un
//! autre monument. On est donc près des autres sans se marcher dessus.

use crate::rng::Rng;
use crate::{dist2, Pos};

pub const MIN_DIST: f32 = 60.0;
pub const MAX_DIST: f32 = 160.0;
/// Distance minimale entre deux monuments.
pub const MONUMENT_SPACING: f32 = 45.0;

pub fn choose_spawn(rng: &mut Rng, online: &[Pos], monuments: &[Pos], world_radius: f32) -> Pos {
    let anchors: Vec<Pos> = if !online.is_empty() {
        online.to_vec()
    } else if !monuments.is_empty() {
        monuments.to_vec()
    } else {
        vec![[0.0, 0.0]]
    };
    let first_player = monuments.is_empty();

    let mut best: Option<(f32, Pos)> = None;
    for attempt in 0..96 {
        // On élargit progressivement la zone si l'endroit est encombré.
        let widen = 1.0 + (attempt / 24) as f32 * 0.75;
        let anchor = anchors[(rng.next_u64() % anchors.len() as u64) as usize];
        let angle = rng.range_f32(0.0, std::f32::consts::TAU);
        let (min, max) = if first_player { (0.0, 40.0) } else { (MIN_DIST, MAX_DIST * widen) };
        let d = rng.range_f32(min, max);
        let mut p = [anchor[0] + angle.cos() * d, anchor[1] + angle.sin() * d];
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let limit = world_radius * 0.95;
        if r > limit {
            p = [p[0] / r * limit, p[1] / r * limit];
        }
        let nearest = monuments
            .iter()
            .map(|m| dist2(*m, p))
            .fold(f32::INFINITY, f32::min);
        if nearest >= MONUMENT_SPACING * MONUMENT_SPACING {
            return p;
        }
        if best.is_none_or(|(n, _)| nearest > n) {
            best = Some((nearest, p));
        }
    }
    best.map(|(_, p)| p).unwrap_or([0.0, 0.0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawns_are_spaced_and_near_others() {
        let mut rng = Rng::new(7);
        let mut monuments: Vec<Pos> = Vec::new();
        for _ in 0..200 {
            let p = choose_spawn(&mut rng, &[], &monuments, 50_000.0);
            for m in &monuments {
                assert!(dist2(*m, p) >= MONUMENT_SPACING * MONUMENT_SPACING - 1.0);
            }
            if !monuments.is_empty() {
                let nearest = monuments.iter().map(|m| dist2(*m, p)).fold(f32::INFINITY, f32::min);
                assert!(nearest.sqrt() < MAX_DIST * 4.0);
            }
            monuments.push(p);
        }
    }
}
