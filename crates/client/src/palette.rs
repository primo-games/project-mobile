//! Esthétique : néon, couleurs pastel, fond sombre.

use bevy::prelude::*;

pub const BACKGROUND: Color = Color::srgb(0.035, 0.03, 0.075);
pub const GROUND: Color = Color::srgb(0.055, 0.05, 0.11);
pub const TEXT: Color = Color::srgb(0.93, 0.92, 1.0);
pub const TEXT_DIM: Color = Color::srgb(0.62, 0.6, 0.78);
pub const ACCENT: f32 = 300.0; // rose-violet
pub const ACCENT2: f32 = 185.0; // menthe-cyan

/// Couleur pastel « surface ».
pub fn pastel(hue: f32) -> Color {
    Color::hsl(hue.rem_euclid(360.0), 0.85, 0.78)
}

/// Couleur pastel plus soutenue (UI, bordures).
pub fn vivid(hue: f32) -> Color {
    Color::hsl(hue.rem_euclid(360.0), 0.9, 0.7)
}

/// Émission lumineuse (HDR) : > 1 pour déclencher le bloom.
pub fn glow(hue: f32, strength: f32) -> LinearRgba {
    let c: LinearRgba = Color::hsl(hue.rem_euclid(360.0), 0.95, 0.72).into();
    // Rendu sans HDR : les valeurs > 1 seraient écrêtées en blanc.
    let strength = strength.min(1.0);
    LinearRgba::rgb(c.red * strength, c.green * strength, c.blue * strength)
}

/// Matériau néon lumineux (non éclairé, brille via le bloom).
pub fn neon_material(hue: f32, strength: f32) -> StandardMaterial {
    // En mode `unlit`, seule la couleur de base est rendue : on y met une couleur HDR (> 1).
    StandardMaterial {
        base_color: Color::LinearRgba(glow(hue, strength)),
        unlit: true,
        fog_enabled: false,
        ..default()
    }
}

/// Matériau « corps » : sombre teinté, légèrement émissif pour rester lisible.
pub fn body_material(hue: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::hsl(hue.rem_euclid(360.0), 0.4, 0.3),
        unlit: true,
        fog_enabled: false,
        ..default()
    }
}

pub fn transparent_neon(hue: f32, _strength: f32, _alpha: f32) -> StandardMaterial {
    // Transparence désactivée pour l'instant (rendu minimal).
    StandardMaterial { base_color: Color::hsl(hue.rem_euclid(360.0), 0.5, 0.45), unlit: true, fog_enabled: false, ..default() }
}
