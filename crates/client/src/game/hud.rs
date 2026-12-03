//! Interface en jeu : infos, joystick tactile, flèche vers son origine, noms.

use bevy::prelude::*;

use super::camera::MainCamera;
use super::monument::MonumentRoot;
use super::player::{LocalPlayer, MoveInput, Nameplate};
use crate::net::{Connection, GameWorld};
use crate::palette::{self, ACCENT, ACCENT2};
use crate::ui_kit::{button, text, UiAction, UiActionFired};
use crate::AppState;

const JOY_RADIUS: f32 = 60.0;
/// Hauteur (px logiques, avant UiScale) de la bande du haut réservée aux boutons.
const TOP_BAND: f32 = 64.0;

#[derive(Component)]
struct InfoText;

#[derive(Component)]
struct HomeArrow;

#[derive(Component)]
struct JoyBase;

#[derive(Component)]
struct JoyKnob;

#[derive(Component)]
struct Banner(f32);

/// Étiquette d'écran qui suit une entité 3D.
#[derive(Component)]
struct Label3d {
    target: Entity,
    height: f32,
}

#[derive(Resource, Default)]
struct Joystick {
    id: Option<u64>,
    origin: Vec2,
    current: Vec2,
}

const MOUSE_ID: u64 = u64::MAX;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Joystick>()
            .add_systems(OnEnter(AppState::InGame), spawn_hud)
            .add_systems(
                Update,
                (
                    joystick,
                    leave_action,
                    update_info,
                    attach_labels,
                    (place_labels, home_arrow, banner),
                )
                    .chain()
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

fn spawn_hud(mut commands: Commands, world: Res<GameWorld>, mut joy: ResMut<Joystick>, mut input: ResMut<MoveInput>) {
    *joy = Joystick::default();
    input.0 = Vec2::ZERO;
    let scoped = DespawnOnExit(AppState::InGame);

    // Barre du haut : infos à gauche, bouton à droite.
    commands.spawn((
        scoped.clone(),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(0.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::FlexStart,
            ..default()
        },
        children![
            (InfoText, text("", 14.0, palette::TEXT)),
            button("Menu", ACCENT, Val::Px(90.0), UiAction::LeaveGame),
        ],
    ));

    // Flèche vers l'origine.
    commands.spawn((
        scoped.clone(),
        HomeArrow,
        Node { position_type: PositionType::Absolute, ..default() },
        Visibility::Hidden,
        children![text("", 14.0, palette::pastel(ACCENT2))],
    ));

    // Joystick flottant.
    let d = JOY_RADIUS * 2.0;
    commands.spawn((
        scoped.clone(),
        JoyBase,
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(d),
            height: Val::Px(d),
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BorderColor::all(palette::vivid(ACCENT2).with_alpha(0.7)),
        BackgroundColor(Color::hsla(ACCENT2, 0.6, 0.5, 0.08)),
    ));
    commands.spawn((
        scoped.clone(),
        JoyKnob,
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(44.0),
            height: Val::Px(44.0),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(palette::pastel(ACCENT2).with_alpha(0.55)),
    ));

    // Message de bienvenue.
    let msg = if world.first_visit {
        "Tu viens d'arriver. Ce monument marque ton point d'origine :\nil est unique et t'appartient."
    } else {
        "Bon retour. Ton monument d'origine t'attend toujours."
    };
    commands.spawn((
        scoped,
        Banner(7.0),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(24.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(text(msg, 16.0, palette::pastel(ACCENT)), TextLayout { justify: Justify::Center, ..default() })],
    ));
}

fn leave_action(mut actions: MessageReader<UiActionFired>, mut next: ResMut<NextState<AppState>>) {
    for UiActionFired(a) in actions.read() {
        if *a == UiAction::LeaveGame {
            next.set(AppState::Menu);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn joystick(
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    ui_scale: Res<UiScale>,
    mut joy: ResMut<Joystick>,
    mut input: ResMut<MoveInput>,
    mut base: Query<(&mut Node, &mut Visibility), (With<JoyBase>, Without<JoyKnob>)>,
    mut knob: Query<(&mut Node, &mut Visibility), (With<JoyKnob>, Without<JoyBase>)>,
) {
    let s = ui_scale.0.max(0.01);
    let top_band = TOP_BAND * s;
    let cursor = windows.single().ok().and_then(|w| w.cursor_position());

    // Démarrage d'un nouveau geste.
    if joy.id.is_none() {
        if let Some(t) = touches.iter_just_pressed().find(|t| t.position().y > top_band) {
            joy.id = Some(t.id());
            joy.origin = t.position();
            joy.current = t.position();
        } else if mouse.just_pressed(MouseButton::Left)
            && let Some(c) = cursor
            && c.y > top_band
        {
            joy.id = Some(MOUSE_ID);
            joy.origin = c;
            joy.current = c;
        }
    }

    // Suivi / fin du geste.
    let mut released = false;
    if let Some(id) = joy.id {
        if id == MOUSE_ID {
            if mouse.pressed(MouseButton::Left) {
                if let Some(c) = cursor {
                    joy.current = c;
                }
            } else {
                released = true;
            }
        } else if let Some(t) = touches.get_pressed(id) {
            joy.current = t.position();
        } else {
            released = true;
        }
    }
    if released {
        joy.id = None;
        input.0 = Vec2::ZERO;
    }

    let active = joy.id.is_some();
    let r = JOY_RADIUS * s;
    let mut delta = joy.current - joy.origin;
    // L'origine suit le doigt s'il s'éloigne trop (joystick « glissant »).
    if delta.length() > r * 1.6 {
        let excess = delta - delta.normalize() * r * 1.6;
        joy.origin += excess;
        delta = joy.current - joy.origin;
    }
    if active {
        let v = delta / r;
        let v = if v.length() > 1.0 { v.normalize() } else { v };
        // Petite zone morte ; écran : y vers le bas.
        input.0 = if v.length() < 0.12 { Vec2::ZERO } else { Vec2::new(v.x, -v.y) };
    }

    if let Ok((mut n, mut vis)) = base.single_mut() {
        *vis = if active { Visibility::Inherited } else { Visibility::Hidden };
        n.left = Val::Px(joy.origin.x / s - JOY_RADIUS);
        n.top = Val::Px(joy.origin.y / s - JOY_RADIUS);
    }
    if let Ok((mut n, mut vis)) = knob.single_mut() {
        *vis = if active { Visibility::Inherited } else { Visibility::Hidden };
        let k = joy.origin + delta.clamp_length_max(r);
        n.left = Val::Px(k.x / s - 22.0);
        n.top = Val::Px(k.y / s - 22.0);
    }
}

fn update_info(
    world: Res<GameWorld>,
    conn: Option<Res<Connection>>,
    player: Query<&Transform, With<LocalPlayer>>,
    mut q: Query<&mut Text, With<InfoText>>,
    time: Res<Time>,
    mut acc: Local<f32>,
) {
    *acc -= time.delta_secs();
    if *acc > 0.0 {
        return;
    }
    *acc = 0.25;
    let (Ok(mut t), Some(info)) = (q.single_mut(), world.info.as_ref()) else { return };
    let mode = conn.map(|c| c.mode.label()).unwrap_or_default();
    let pos = player.single().map(|p| p.translation).unwrap_or_default();
    let online = world.players.len().max(1);
    t.0 = format!(
        "{}  ·  {}\n{} en ligne · {} monuments\nx {:.0}  z {:.0}",
        info.name,
        mode,
        online,
        world.monuments.len(),
        pos.x,
        pos.z
    );
}

/// Ajoute une étiquette d'écran aux entités nommées (joueurs, monuments).
fn attach_labels(
    mut commands: Commands,
    new_players: Query<(Entity, &Nameplate), Added<Nameplate>>,
    new_monuments: Query<(Entity, &MonumentRoot), Added<MonumentRoot>>,
    world: Res<GameWorld>,
) {
    for (e, n) in &new_players {
        commands.spawn((
            Label3d { target: e, height: 3.4 },
            DespawnOnExit(AppState::InGame),
            Node { position_type: PositionType::Absolute, ..default() },
            text(n.0.clone(), 13.0, palette::TEXT),
        ));
    }
    for (e, m) in &new_monuments {
        let mine = world.me == Some(m.owner);
        let label = if mine { "Ton origine".to_string() } else { format!("Origine de {}", m.name) };
        commands.spawn((
            Label3d { target: e, height: 11.0 },
            DespawnOnExit(AppState::InGame),
            Node { position_type: PositionType::Absolute, ..default() },
            text(label, 14.0, palette::pastel(m.owner.hue())),
        ));
    }
}

fn place_labels(
    mut commands: Commands,
    cam: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    targets: Query<&GlobalTransform>,
    mut labels: Query<(Entity, &Label3d, &mut Node, &mut Visibility, &ComputedNode)>,
    ui_scale: Res<UiScale>,
) {
    let Ok((camera, cam_t)) = cam.single() else { return };
    let s = ui_scale.0.max(0.01);
    for (e, l, mut node, mut vis, computed) in &mut labels {
        let Ok(t) = targets.get(l.target) else {
            commands.entity(e).despawn();
            continue;
        };
        let world_pos = t.translation() + Vec3::Y * l.height;
        match camera.world_to_viewport(cam_t, world_pos) {
            Ok(p) => {
                let size = computed.size() * computed.inverse_scale_factor();
                node.left = Val::Px(p.x / s - size.x / 2.0);
                node.top = Val::Px(p.y / s - size.y);
                *vis = Visibility::Inherited;
            }
            Err(_) => *vis = Visibility::Hidden,
        }
    }
}

/// Quand son monument est hors de l'écran, une flèche au bord indique la direction.
fn home_arrow(
    world: Res<GameWorld>,
    cam: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    player: Query<&Transform, With<LocalPlayer>>,
    windows: Query<&Window>,
    ui_scale: Res<UiScale>,
    mut arrow: Query<(&mut Node, &mut Visibility, &Children, &ComputedNode), With<HomeArrow>>,
    mut texts: Query<&mut Text>,
) {
    let (Ok((camera, cam_t)), Ok(p), Ok(win), Ok((mut node, mut vis, children, computed))) =
        (cam.single(), player.single(), windows.single(), arrow.single_mut())
    else {
        return;
    };
    let Some(m) = world.my_monument() else {
        *vis = Visibility::Hidden;
        return;
    };
    let home = Vec3::new(m.pos[0], 2.0, m.pos[1]);
    let size = Vec2::new(win.width(), win.height());
    let on_screen = camera
        .world_to_viewport(cam_t, home)
        .map(|v| v.x > 0.0 && v.y > 0.0 && v.x < size.x && v.y < size.y)
        .unwrap_or(false);
    if on_screen {
        *vis = Visibility::Hidden;
        return;
    }
    // Direction au sol, projetée à l'écran (haut = -Z).
    let d = Vec2::new(home.x - p.translation.x, home.z - p.translation.z);
    let dist = d.length();
    let dir = d.normalize_or_zero();
    let center = size / 2.0;
    let margin = 70.0 * ui_scale.0;
    let half = center - Vec2::splat(margin);
    let k = (half.x / dir.x.abs().max(1e-4)).min(half.y / dir.y.abs().max(1e-4));
    let at = center + dir * k;
    let arrow_char = {
        let a = dir.y.atan2(dir.x).to_degrees();
        match ((a + 360.0 + 22.5) % 360.0 / 45.0) as i32 {
            0 => ">",
            1 => "v>",
            2 => "v",
            3 => "<v",
            4 => "<",
            5 => "<^",
            6 => "^",
            _ => "^>",
        }
    };
    if let Some(c) = children.first()
        && let Ok(mut t) = texts.get_mut(*c)
    {
        t.0 = format!("{arrow_char} origine {:.0} m", dist);
    }
    let s = ui_scale.0.max(0.01);
    let sz = computed.size() * computed.inverse_scale_factor();
    node.left = Val::Px(at.x / s - sz.x / 2.0);
    node.top = Val::Px(at.y / s - sz.y / 2.0);
    *vis = Visibility::Inherited;
}

fn banner(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Banner, &Children)>,
    mut colors: Query<&mut TextColor>,
) {
    for (e, mut b, children) in &mut q {
        b.0 -= time.delta_secs();
        if b.0 <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let alpha = (b.0 / 1.5).min(1.0);
        for c in children.iter() {
            if let Ok(mut col) = colors.get_mut(c) {
                col.0 = col.0.with_alpha(alpha);
            }
        }
    }
}
