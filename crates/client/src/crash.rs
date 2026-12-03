//! Diagnostic des plantages sur téléphone (sans câble ni logcat).
//!
//! - Un hook de panique écrit le message dans `crash.txt` (dossier de l'app).
//! - Un fichier témoin `running.flag` existe tant que l'app est au premier plan :
//!   s'il est encore là au lancement suivant, l'app s'est arrêtée brutalement
//!   (panique ou plantage natif du pilote graphique).
//! Au lancement suivant, le menu affiche l'erreur et passe en graphismes réduits.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::window::AppLifecycle;

use crate::storage::data_dir;

fn crash_path() -> PathBuf {
    data_dir().join("crash.txt")
}

fn flag_path() -> PathBuf {
    data_dir().join("running.flag")
}

/// Résultat de l'analyse au démarrage.
#[derive(Resource, Clone, Debug, Default)]
pub struct CrashReport {
    /// La session précédente s'est terminée brutalement.
    pub previous_crashed: bool,
    /// Message de panique éventuel.
    pub message: Option<String>,
}

/// À appeler tout au début : installe le hook et analyse la session précédente.
pub fn init() -> CrashReport {
    let _ = std::fs::create_dir_all(data_dir());
    let previous_crashed = flag_path().exists();
    let message = std::fs::read_to_string(crash_path()).ok().filter(|s| !s.trim().is_empty());
    if message.is_some() {
        let _ = std::fs::rename(crash_path(), data_dir().join("crash-last.txt"));
    }
    set_flag(true);

    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current().name().unwrap_or("?").to_string();
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "panique".to_string()
        };
        let loc = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let text = format!(
            "v{} build {} · thread {thread}\n{loc}\n{msg}\n",
            env!("CARGO_PKG_VERSION"),
            option_env!("NEON_BUILD").unwrap_or("dev")
        );
        let _ = std::fs::write(crash_path(), text);
        previous(info);
    }));

    CrashReport { previous_crashed: previous_crashed || message.is_some(), message }
}

fn set_flag(on: bool) {
    if on {
        let _ = std::fs::write(flag_path(), b"1");
    } else {
        let _ = std::fs::remove_file(flag_path());
    }
}

pub struct CrashPlugin;

impl Plugin for CrashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, track_lifecycle).add_systems(Last, on_exit);
    }
}

/// Passer en arrière-plan n'est pas un plantage : on retire le témoin
/// (Android tue souvent les apps en arrière-plan sans prévenir).
fn track_lifecycle(mut events: MessageReader<AppLifecycle>) {
    for e in events.read() {
        match e {
            AppLifecycle::WillSuspend | AppLifecycle::Suspended => set_flag(false),
            AppLifecycle::WillResume | AppLifecycle::Running => set_flag(true),
            AppLifecycle::Idle => {}
        }
    }
}

fn on_exit(mut exit: MessageReader<AppExit>) {
    if exit.read().next().is_some() {
        set_flag(false);
    }
}
