//! NEON·FORGE — client.
//!
//! Le même code sert pour Android (bibliothèque `cdylib` chargée par
//! `NativeActivity`), le desktop (binaire `neonforge`) et, plus tard, le web.

use bevy::prelude::*;
use bevy::window::WindowResized;

pub mod crash;
pub mod game;
pub mod menu;
pub mod net;
pub mod palette;
pub mod settings;
pub mod storage;
pub mod ui_kit;

/// États de l'application.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Menu,
    Connecting,
    InGame,
}

#[bevy_main]
pub fn main() {
    run();
}

pub fn run() {
    let crash = crash::init();
    let mut graphics = settings::Graphics::load();
    if crash.previous_crashed && graphics.high {
        // Plantage précédent : on retente en rendu simple.
        graphics.high = false;
        graphics.save();
    }
    settings::HIGH_QUALITY.store(graphics.high, std::sync::atomic::Ordering::Relaxed);
    let profile = storage::Profile::load_or_create();
    info!("Profil : {} ({})", profile.name, profile.secret.public_id().short());

    let mut app = App::new();
    app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "NEON·FORGE".into(),
                        resolution: (1280, 720).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(bevy::log::LogPlugin {
                    filter: "info,wgpu=error,naga=warn,neonforge=debug".into(),
                    ..default()
                }),
        );
    // Police embarquée (Inter, licence OFL) : accents français et « · ».
    app.world_mut()
        .resource_mut::<Assets<Font>>()
        .insert(AssetId::default(), Font::from_bytes(include_bytes!("../assets/fonts/Inter-SemiBold.otf").to_vec()))
        .expect("police");
    app.insert_resource(profile)
        .insert_resource(crash.clone())
        .insert_resource(graphics)
        .insert_resource(net::MenuNotice(crash.previous_crashed.then(|| match &crash.message {
            Some(m) => format!("L'app s'est fermée à cause d'une erreur (graphismes réduits activés) :\n{m}"),
            None => "L'app s'est fermée de façon inattendue : graphismes réduits activés.".to_string(),
        })))
        .insert_resource(ClearColor(palette::BACKGROUND))
        .insert_resource(bevy::light::GlobalAmbientLight {
            color: Color::srgb(0.75, 0.7, 1.0),
            brightness: 350.0,
            ..default()
        })
        .init_state::<AppState>()
        .add_plugins((crash::CrashPlugin, settings::SettingsPlugin, net::NetPlugin, menu::MenuPlugin, game::GamePlugin, ui_kit::UiKitPlugin))
        .add_systems(Startup, game::camera::spawn_camera)
        .add_systems(Update, adapt_ui_scale)
        .run();
}

/// Mise à l'échelle de l'interface selon la taille de l'écran (téléphone, tablette, PC).
fn adapt_ui_scale(mut resized: MessageReader<WindowResized>, windows: Query<&Window>, mut scale: ResMut<UiScale>) {
    if resized.read().last().is_none() && scale.is_changed() {
        return;
    }
    if let Ok(w) = windows.single() {
        let short = w.width().min(w.height());
        if short > 0.0 {
            scale.0 = (short / 420.0).clamp(0.75, 2.5);
        }
    }
}
