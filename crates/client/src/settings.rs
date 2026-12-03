//! Réglages graphiques (persistés), appliqués à la caméra.

use std::sync::atomic::{AtomicBool, Ordering};

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::camera::Hdr;
use bevy::render::view::Msaa;

use crate::game::camera::MainCamera;
use crate::storage::data_dir;

/// Lu par `palette::glow` : en qualité réduite (sans HDR), l'émission est
/// atténuée pour garder les teintes pastel au lieu de saturer en blanc.
pub static HIGH_QUALITY: AtomicBool = AtomicBool::new(true);

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Graphics {
    /// HDR + bloom + MSAA ×4. Sinon : rendu simple, plus léger et plus compatible.
    pub high: bool,
}

impl Graphics {
    fn path() -> std::path::PathBuf {
        data_dir().join("graphics.txt")
    }

    pub fn load() -> Self {
        let high = std::fs::read_to_string(Self::path()).map(|s| s.trim() != "low").unwrap_or(true);
        Graphics { high }
    }

    pub fn save(&self) {
        let _ = std::fs::write(Self::path(), if self.high { "high" } else { "low" });
    }

    pub fn label(&self) -> &'static str {
        if self.high { "Graphismes : élevés" } else { "Graphismes : réduits" }
    }
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, apply_graphics);
    }
}

fn apply_graphics(
    mut commands: Commands,
    graphics: Res<Graphics>,
    cams: Query<Entity, With<MainCamera>>,
    added: Query<(), Added<MainCamera>>,
) {
    HIGH_QUALITY.store(graphics.high, Ordering::Relaxed);
    if !graphics.is_changed() && added.is_empty() {
        return;
    }
    for cam in &cams {
        let mut e = commands.entity(cam);
        if graphics.high {
            e.insert((Hdr, Msaa::Sample4, Bloom { intensity: 0.22, ..Bloom::NATURAL }, Tonemapping::TonyMcMapface));
        } else {
            e.remove::<(Bloom, Hdr)>().insert((Msaa::Off, Tonemapping::TonyMcMapface));
        }
    }
}

pub fn is_high() -> bool {
    HIGH_QUALITY.load(Ordering::Relaxed)
}
