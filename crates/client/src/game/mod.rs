//! Le jeu : monde ouvert vu de dessus (2.5D), géométrique et néon.

use bevy::prelude::*;

pub mod camera;
pub mod decor;
pub mod hud;
pub mod monument;
pub mod player;

/// Rotation continue (animation).
#[derive(Component)]
pub struct Spin {
    pub axis: Vec3,
    pub speed: f32,
}

/// Flottement vertical (animation).
#[derive(Component)]
pub struct Bob {
    pub base: f32,
    pub amplitude: f32,
    pub speed: f32,
    pub phase: f32,
}

/// Pulsation d'échelle (animation).
#[derive(Component)]
pub struct Pulse {
    pub base: Vec3,
    pub amount: f32,
    pub speed: f32,
}

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            camera::CameraPlugin,
            player::PlayerPlugin,
            monument::MonumentPlugin,
            decor::DecorPlugin,
            hud::HudPlugin,
        ))
        .add_systems(Update, animate);
    }
}

fn animate(
    time: Res<Time>,
    mut spins: Query<(&Spin, &mut Transform), (Without<Bob>, Without<Pulse>)>,
    mut bobs: Query<(&Bob, &mut Transform, Option<&Spin>), Without<Pulse>>,
    mut pulses: Query<(&Pulse, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    for (s, mut tr) in &mut spins {
        tr.rotate(Quat::from_axis_angle(s.axis, s.speed * dt));
    }
    for (b, mut tr, spin) in &mut bobs {
        tr.translation.y = b.base + (t * b.speed + b.phase).sin() * b.amplitude;
        if let Some(s) = spin {
            tr.rotate(Quat::from_axis_angle(s.axis, s.speed * dt));
        }
    }
    for (p, mut tr) in &mut pulses {
        tr.scale = p.base * (1.0 + (t * p.speed).sin() * p.amount);
    }
}

/// Entité 3D → position 2D du protocole.
pub fn to_pos(v: Vec3) -> neon_shared::Pos {
    [v.x, v.z]
}

/// Position 2D du protocole → point 3D au sol.
pub fn from_pos(p: neon_shared::Pos, y: f32) -> Vec3 {
    Vec3::new(p[0], y, p[1])
}

