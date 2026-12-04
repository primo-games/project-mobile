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
    /// Moteur OpenGL ES au lieu de Vulkan (Android ; pris en compte au redémarrage).
    pub gl: bool,
}

impl Graphics {
    fn path() -> std::path::PathBuf {
        data_dir().join("graphics.txt")
    }

    pub fn load() -> Self {
        let text = std::fs::read_to_string(Self::path()).unwrap_or_default();
        let high = !text.lines().any(|l| l.trim() == "low");
        let gl = text.lines().any(|l| l.trim() == "gl");
        Graphics { high, gl }
    }

    pub fn save(&self) {
        let text = format!("{}\n{}\n", if self.high { "high" } else { "low" }, if self.gl { "gl" } else { "vulkan" });
        let _ = std::fs::write(Self::path(), text);
    }

    pub fn backend_label(&self) -> &'static str {
        if self.gl { "Moteur : OpenGL ES" } else { "Moteur : Vulkan" }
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
