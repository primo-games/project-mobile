//! Caméra 2.5D : perspective plongeante, bloom (néon) et brouillard.

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;

use super::player::LocalPlayer;
use crate::palette;
use crate::AppState;

#[derive(Component)]
pub struct MainCamera;

/// Décalage de la caméra par rapport au point suivi.
pub const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 44.0, 30.0);

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, orbit_menu.run_if(not(in_state(AppState::InGame))))
            .add_systems(PostUpdate, follow_player.before(TransformSystems::Propagate).run_if(in_state(AppState::InGame)));
    }
}

pub fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        MainCamera,
        Projection::Perspective(PerspectiveProjection { fov: 34f32.to_radians(), ..default() }),
        Tonemapping::TonyMcMapface,
        Bloom { intensity: 0.22, ..Bloom::NATURAL },
        DistanceFog {
            color: palette::BACKGROUND,
            falloff: FogFalloff::Linear { start: 70.0, end: 170.0 },
            ..default()
        },
        Transform::from_translation(CAMERA_OFFSET).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn orbit_menu(time: Res<Time>, mut cam: Query<&mut Transform, With<MainCamera>>) {
    let Ok(mut t) = cam.single_mut() else { return };
    let a = time.elapsed_secs() * 0.12;
    let r = 30.0;
    let eye = Vec3::new(a.cos() * r, 15.0, a.sin() * r);
    // Le monument est décalé vers la droite de l'écran pour laisser place au menu.
    let look = Vec3::new(0.0, 6.0, 0.0);
    let base = Transform::from_translation(eye).looking_at(look, Vec3::Y);
    let shifted = look - base.right() * 9.0;
    *t = Transform::from_translation(eye - base.right() * 9.0).looking_at(shifted, Vec3::Y);
}

fn follow_player(
    time: Res<Time>,
    player: Query<&Transform, (With<LocalPlayer>, Without<MainCamera>)>,
    mut cam: Query<&mut Transform, With<MainCamera>>,
    mut snapped: Local<bool>,
) {
    let (Ok(p), Ok(mut c)) = (player.single(), cam.single_mut()) else {
        *snapped = false;
        return;
    };
    let target = p.translation + CAMERA_OFFSET;
    let k = 1.0 - (-6.0 * time.delta_secs()).exp();
    let pos = if *snapped && c.translation.distance(target) < 80.0 { c.translation.lerp(target, k) } else { target };
    *snapped = true;
    *c = Transform::from_translation(pos).looking_at(pos - CAMERA_OFFSET, Vec3::Y);
}
