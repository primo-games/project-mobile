//! Caméra 2.5D : perspective plongeante, bloom (néon) et brouillard.

use bevy::prelude::*;

use super::player::LocalPlayer;
use crate::AppState;

#[derive(Component)]
pub struct MainCamera;

/// Décalage de la caméra par rapport au point suivi.
pub const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 44.0, 30.0);

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, adapt_fov)
            .add_systems(Update, orbit_menu.run_if(not(in_state(AppState::InGame))))
            .add_systems(PostUpdate, follow_player.before(TransformSystems::Propagate).run_if(in_state(AppState::InGame)));
    }
}

pub fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        MainCamera,
        Projection::Perspective(PerspectiveProjection { fov: 34f32.to_radians(), ..default() }),
        Transform::from_translation(CAMERA_OFFSET).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn orbit_menu(time: Res<Time>, windows: Query<&Window>, mut cam: Query<&mut Transform, With<MainCamera>>) {
    let Ok(mut t) = cam.single_mut() else { return };
    let portrait = windows.single().map(|w| w.height() > w.width()).unwrap_or(true);
    let a = time.elapsed_secs() * 0.12;
    let r = 34.0;
    let eye = Vec3::new(a.cos() * r, 16.0, a.sin() * r);
    let look = Vec3::new(0.0, 6.0, 0.0);
    let base = Transform::from_translation(eye).looking_at(look, Vec3::Y);
    // Le monument est décalé pour laisser la place au menu : vers le haut en
    // portrait, vers la droite en paysage.
    let offset = if portrait { base.up() * 11.0 } else { base.right() * 9.0 };
    *t = Transform::from_translation(eye - offset).looking_at(look - offset, Vec3::Y);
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

/// En portrait l'angle de vue vertical est élargi pour garder assez de champ
/// horizontal autour du joueur.
fn adapt_fov(windows: Query<&Window>, mut cams: Query<&mut Projection, With<MainCamera>>) {
    let Ok(w) = windows.single() else { return };
    let aspect = w.width() / w.height().max(1.0);
    let fov = if aspect < 1.0 { 58f32 } else { 34f32 }.to_radians();
    for mut p in &mut cams {
        if let Projection::Perspective(pp) = p.as_mut()
            && (pp.fov - fov).abs() > 1e-3
        {
            pp.fov = fov;
        }
    }
}
