//! Réglages graphiques (persistés). Pour l'instant le rendu est volontairement
//! minimal (couleurs plates, sans éclairage ni post-traitement) : on vise la
//! stabilité sur les téléphones d'entrée de gamme avant l'esthétique.

use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::prelude::*;
use bevy::render::view::Msaa;

use crate::game::camera::MainCamera;
use crate::storage::data_dir;

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Graphics {
    /// Moteur OpenGL ES au lieu de Vulkan (Android ; pris en compte au redémarrage).
    pub gl: bool,
}

impl Graphics {
    fn path() -> std::path::PathBuf {
        data_dir().join("graphics.txt")
    }

    pub fn load() -> Self {
        let text = std::fs::read_to_string(Self::path()).unwrap_or_default();
        Graphics { gl: text.lines().any(|l| l.trim() == "gl") }
    }

    pub fn save(&self) {
        let _ = std::fs::write(Self::path(), if self.gl { "gl\n" } else { "vulkan\n" });
    }

    pub fn backend_label(&self) -> &'static str {
        if self.gl { "Moteur : OpenGL ES" } else { "Moteur : Vulkan" }
    }
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, setup_camera);
    }
}

/// Caméra la plus simple possible : pas de HDR, pas de MSAA, pas de tonemapping.
fn setup_camera(mut commands: Commands, cams: Query<Entity, Added<MainCamera>>) {
    for cam in &cams {
        commands.entity(cam).insert((Msaa::Off, Tonemapping::None, DebandDither::Disabled));
    }
}
