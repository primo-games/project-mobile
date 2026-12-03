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
    // Sans HDR, les valeurs > 1 sont écrêtées : on garde la teinte.
    let strength = if crate::settings::is_high() { strength } else { strength.min(1.0) };
    LinearRgba::rgb(c.red * strength, c.green * strength, c.blue * strength)
}

/// Matériau néon lumineux (non éclairé, brille via le bloom).
pub fn neon_material(hue: f32, strength: f32) -> StandardMaterial {
    // En mode `unlit`, seule la couleur de base est rendue : on y met une couleur HDR (> 1).
    StandardMaterial {
        base_color: Color::LinearRgba(glow(hue, strength)),
        unlit: true,
        ..default()
    }
}

/// Matériau « corps » : sombre teinté, légèrement émissif pour rester lisible.
pub fn body_material(hue: f32) -> StandardMaterial {
    let base = Color::hsl(hue.rem_euclid(360.0), 0.45, 0.22);
    StandardMaterial {
        base_color: base,
        emissive: glow(hue, 0.12),
        perceptual_roughness: 0.55,
        metallic: 0.1,
        ..default()
    }
}

pub fn transparent_neon(hue: f32, strength: f32, alpha: f32) -> StandardMaterial {
    let g = glow(hue, strength * alpha);
    StandardMaterial {
        base_color: Color::LinearRgba(LinearRgba::new(g.red, g.green, g.blue, alpha)),
        unlit: true,
        fog_enabled: false,
        alpha_mode: AlphaMode::Add,
        ..default()
    }
}
