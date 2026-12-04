//! NEON·FORGE — client.
//!
//! Le même code sert pour Android (bibliothèque `cdylib` chargée par
//! `NativeActivity`), le desktop (binaire `neonforge`) et, plus tard, le web.

use bevy::prelude::*;
use bevy::window::WindowResized;

pub mod crash;
pub mod game;
pub mod logfile;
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
    logfile::rotate();
    let mut graphics = settings::Graphics::load();
    let mut fallback = None;
    if crash.previous_crashed {
        // Plantage précédent : on retente avec un rendu plus simple, puis un autre moteur.
        if graphics.high {
            graphics.high = false;
            fallback = Some("graphismes réduits activés");
        } else if cfg!(target_os = "android") && !graphics.gl {
            graphics.gl = true;
            fallback = Some("moteur OpenGL ES activé");
        }
        graphics.save();
    }
    let crash_notice = crash.previous_crashed.then(|| {
        let mut s = match &crash.message {
            Some(m) => format!("L'app s'est fermée sur une erreur :\n{}", m.trim()),
            None => "L'app s'est fermée de façon inattendue.".to_string(),
        };
        if let Some(f) = fallback {
            s.push_str(&format!("\n→ {f}."));
        }
        if crash.message.is_none() {
            for l in logfile::previous_tail(5) {
                s.push('\n');
                s.push_str(&l);
            }
        }
        s
    });
    settings::HIGH_QUALITY.store(graphics.high, std::sync::atomic::Ordering::Relaxed);
    let profile = storage::Profile::load_or_create();
    info!("Profil : {} ({})", profile.name, profile.secret.public_id().short());

    let mut app = App::new();
    app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "NEON·FORGE".into(),
                        resolution: window_size().into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(bevy::log::LogPlugin {
                    filter: "info,wgpu=warn,wgpu_hal=warn,naga=warn,neonforge=debug".into(),
                    custom_layer: logfile::layer,
                    ..default()
                })
                .set(render_plugin(&graphics)),
        );
    // Police embarquée (Inter, licence OFL) : accents français et « · ».
    app.world_mut()
        .resource_mut::<Assets<Font>>()
        .insert(AssetId::default(), Font::from_bytes(include_bytes!("../assets/fonts/Inter-SemiBold.otf").to_vec()))
        .expect("police");
    app.insert_resource(profile)
        .insert_resource(crash.clone())
        .insert_resource(graphics)
        .insert_resource(net::MenuNotice(crash_notice))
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

/// Taille de fenêtre desktop ; `NEON_WINDOW=800x360` simule un téléphone.
fn window_size() -> (u32, u32) {
    std::env::var("NEON_WINDOW")
        .ok()
        .and_then(|s| s.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))))
        .unwrap_or((1280, 720))
}

fn render_plugin(graphics: &settings::Graphics) -> bevy::render::RenderPlugin {
    use bevy::render::settings::{Backends, RenderCreation, WgpuSettings};
    let mut wgpu = WgpuSettings::default(); // desktop : choix automatique
    if cfg!(target_os = "android") {
        wgpu.backends = Some(if graphics.gl { Backends::GL } else { Backends::VULKAN });
    }
    info!("Rendu : {:?} (graphismes {})", wgpu.backends, if graphics.high { "élevés" } else { "réduits" });
    bevy::render::RenderPlugin { render_creation: RenderCreation::Automatic(Box::new(wgpu)), ..default() }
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
