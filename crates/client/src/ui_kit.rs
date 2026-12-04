//! Petits outils d'interface : boutons néon et actions.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button};

use crate::palette;

/// Action déclenchée par un bouton.
#[derive(Component, Clone, Debug, PartialEq)]
pub enum UiAction {
    Solo,
    Host,
    OpenJoin,
    Back,
    Key(char),
    Backspace,
    Connect,
    ConnectTo(String),
    LeaveGame,
    ToggleGraphics,
    ToggleBackend,
}

#[derive(Message, Clone, Debug)]
pub struct UiActionFired(pub UiAction);

/// Style d'un bouton néon (teinte).
#[derive(Component, Clone, Copy)]
pub struct NeonButton {
    pub hue: f32,
}

pub struct UiKitPlugin;

impl Plugin for UiKitPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<UiActionFired>()
            .add_observer(on_activate)
            .add_systems(Update, style_buttons);
    }
}

fn on_activate(ev: On<Activate>, q: Query<&UiAction>, mut out: MessageWriter<UiActionFired>) {
    if let Ok(action) = q.get(ev.entity) {
        out.write(UiActionFired(action.clone()));
    }
}

pub fn text(s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(s),
        TextFont { font_size: FontSize::Px(size), ..default() },
        TextColor(color),
    )
}

/// Bouton néon standard.
pub fn button(label: impl Into<String>, hue: f32, width: Val, action: UiAction) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        action,
        NeonButton { hue },
        Node {
            width,
            height: Val::Px(46.0),
            margin: UiRect::all(Val::Px(5.0)),
            border: UiRect::all(Val::Px(2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(12.0)),
            ..default()
        },
        BorderColor::all(palette::vivid(hue)),
        BackgroundColor(Color::hsla(hue, 0.6, 0.2, 0.55)),
        children![text(label, 18.0, palette::TEXT)],
    )
}

/// Petit bouton (réglages).
pub fn small_button(label: impl Into<String>, hue: f32, action: UiAction) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        action,
        NeonButton { hue },
        Node {
            height: Val::Px(30.0),
            padding: UiRect::horizontal(Val::Px(10.0)),
            margin: UiRect::all(Val::Px(3.0)),
            border: UiRect::all(Val::Px(1.5)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(8.0)),
            ..default()
        },
        BorderColor::all(palette::vivid(hue)),
        BackgroundColor(Color::hsla(hue, 0.6, 0.2, 0.55)),
        children![text(label, 13.0, palette::TEXT)],
    )
}

/// Petite touche carrée (clavier d'adresse).
pub fn key(label: impl Into<String>, hue: f32, action: UiAction) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        action,
        NeonButton { hue },
        Node {
            width: Val::Px(52.0),
            height: Val::Px(40.0),
            margin: UiRect::all(Val::Px(3.0)),
            border: UiRect::all(Val::Px(2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(8.0)),
            ..default()
        },
        BorderColor::all(palette::vivid(hue)),
        BackgroundColor(Color::hsla(hue, 0.6, 0.2, 0.55)),
        children![text(label, 18.0, palette::TEXT)],
    )
}

fn style_buttons(
    mut q: Query<(&NeonButton, &Hovered, Has<Pressed>, &mut BackgroundColor, &mut BorderColor), With<Button>>,
) {
    for (b, hovered, pressed, mut bg, mut border) in &mut q {
        let (alpha, light) = if pressed {
            (0.9, 0.45)
        } else if hovered.get() {
            (0.75, 0.3)
        } else {
            (0.55, 0.2)
        };
        let target = Color::hsla(b.hue, 0.6, light, alpha);
        if bg.0 != target {
            bg.0 = target;
            *border = BorderColor::all(if pressed { palette::pastel(b.hue) } else { palette::vivid(b.hue) });
        }
    }
}
