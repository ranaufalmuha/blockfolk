use bevy::ecs::observer::On;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::ui_widgets::{Activate, Button};
use game_core::{MAX_WORLD_NAME_LEN, PlayerState, WorldName};

use crate::features::inventory::InventoryState;
use crate::features::player::PlayerView;
use crate::features::world::WorldState;
use crate::shared::audio::play_sfx;

pub const PREVIEW_GENERATION: u64 = 1;

const ACCENT: Color = Color::srgb(0.98, 0.78, 0.32);
const TEXT_MAIN: Color = Color::srgb(0.94, 0.96, 1.0);
const TEXT_MUTED: Color = Color::srgb(0.6, 0.68, 0.82);
const CARD_BG: Color = Color::srgba(0.08, 0.12, 0.21, 0.94);
const CARD_BORDER: Color = Color::srgb(0.24, 0.33, 0.52);

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Menu,
    InWorld,
}

#[derive(Resource)]
pub struct PreviewWorldName(pub String);

impl Default for PreviewWorldName {
    fn default() -> Self {
        Self("BLOCKFOLK".into())
    }
}

#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct MenuText;

#[derive(Component, Clone, Copy)]
enum MenuButton {
    Enter,
    Exit,
}

#[derive(Component)]
struct OfflineHud;

pub struct NavigatorPlugin;

impl Plugin for NavigatorPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .init_resource::<PreviewWorldName>()
            .add_observer(on_menu_button)
            .add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(OnExit(AppState::Menu), despawn_menu)
            .add_systems(OnEnter(AppState::InWorld), enter_world)
            .add_systems(OnExit(AppState::InWorld), leave_world)
            .add_systems(
                Update,
                (menu_input, update_menu_text).run_if(in_state(AppState::Menu)),
            )
            .add_systems(Update, world_controls.run_if(in_state(AppState::InWorld)));
    }
}

fn text_style(size: f32, color: Color) -> (TextFont, TextColor) {
    (
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

fn spawn_menu(mut commands: Commands) {
    commands
        .spawn((
            MenuRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::auto(Color::srgb(0.04, 0.07, 0.14)),
                ColorStop::auto(Color::srgb(0.08, 0.12, 0.22)),
                ColorStop::auto(Color::srgb(0.05, 0.07, 0.13)),
            ])),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(14.0),
                    padding: UiRect::axes(Val::Px(40.0), Val::Px(32.0)),
                    width: Val::Px(640.0),
                    max_width: Val::Percent(92.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(22.0)),
                    ..default()
                },
                BackgroundColor(CARD_BG),
                BorderColor::all(CARD_BORDER),
                BoxShadow::new(
                    Color::srgba(0.0, 0.0, 0.0, 0.45),
                    Val::Px(0.0),
                    Val::Px(16.0),
                    Val::Px(0.0),
                    Val::Px(48.0),
                ),
            ))
            .with_children(|card| {
                card.spawn((
                    Text::new("OFFLINE PREVIEW  |  LOCAL ONLY"),
                    text_style(12.0, ACCENT),
                ));
                card.spawn((
                    Text::new("BLOCKFOLK"),
                    text_style(72.0, TEXT_MAIN),
                    TextShadow {
                        offset: Vec2::new(0.0, 4.0),
                        color: Color::srgba(0.0, 0.0, 0.0, 0.55),
                    },
                ));
                card.spawn((
                    Text::new("Build. Farm. Trade. Own your world."),
                    text_style(17.0, TEXT_MUTED),
                ));
                card.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(1.0),
                        margin: UiRect::vertical(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.4, 0.5, 0.7, 0.25)),
                ));

                card.spawn((Text::new("WORLD NAME"), text_style(12.0, TEXT_MUTED)));
                card.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(12.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.03, 0.05, 0.1, 0.8)),
                    BorderColor::all(Color::srgb(0.35, 0.46, 0.68)),
                ))
                .with_child((
                    Text::new(menu_name(&PreviewWorldName::default().0)),
                    text_style(26.0, ACCENT),
                    MenuText,
                ));
                card.spawn((
                    Text::new("Type A-Z / 0-9 to rename  |  Backspace to delete"),
                    text_style(12.0, TEXT_MUTED),
                ));

                card.spawn(Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(12.0),
                    margin: UiRect::top(Val::Px(6.0)),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Button,
                        MenuButton::Enter,
                        Node {
                            flex_grow: 1.0,
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(15.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            ..default()
                        },
                        BackgroundColor(ACCENT),
                    ))
                    .with_child((
                        Text::new("ENTER WORLD  >  Enter"),
                        text_style(17.0, Color::srgb(0.06, 0.08, 0.14)),
                    ));
                    row.spawn((
                        Button,
                        MenuButton::Exit,
                        Node {
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(15.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.16, 0.2, 0.32, 0.7)),
                        BorderColor::all(CARD_BORDER),
                    ))
                    .with_child((Text::new("EXIT  |  Esc"), text_style(16.0, TEXT_MAIN)));
                });

                card.spawn((Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(6.0),
                    margin: UiRect::top(Val::Px(10.0)),
                    ..default()
                },))
                    .with_children(|col| {
                        for hints in [
                            ["WASD / Arrows  Move", "Space  Jump", "LMB  Break"],
                            ["RMB  Place", "1-9  Hotbar", "R  Reset"],
                        ] {
                            col.spawn(Node {
                                column_gap: Val::Px(24.0),
                                ..default()
                            })
                            .with_children(|row| {
                                for hint in hints {
                                    row.spawn((Text::new(hint), text_style(12.0, TEXT_MUTED)));
                                }
                            });
                        }
                    });
                card.spawn((
                    Text::new("Local test items only  |  Not connected to Solana"),
                    text_style(11.0, Color::srgba(0.6, 0.68, 0.82, 0.7)),
                ));
            });
        });
}

fn despawn_menu(mut commands: Commands, roots: Query<Entity, With<MenuRoot>>) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}

fn menu_name(name: &str) -> String {
    format!("{name}_")
}

fn update_menu_text(name: Res<PreviewWorldName>, mut texts: Query<&mut Text, With<MenuText>>) {
    if !name.is_changed() {
        return;
    }
    let label = menu_name(&name.0);
    for mut text in &mut texts {
        text.0 = label.clone();
    }
}

fn menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut keyboard: MessageReader<KeyboardInput>,
    mut name: ResMut<PreviewWorldName>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    let mut typed = false;
    for event in keyboard.read() {
        if event.state != ButtonState::Pressed || event.repeat {
            continue;
        }
        if let Key::Character(text) = &event.logical_key {
            for ch in text.chars() {
                let upper = ch.to_ascii_uppercase();
                if (upper.is_ascii_uppercase() || upper.is_ascii_digit())
                    && name.0.len() < MAX_WORLD_NAME_LEN
                {
                    name.0.push(upper);
                    typed = true;
                }
            }
        }
    }
    if keys.just_pressed(KeyCode::Backspace) && name.0.pop().is_some() {
        typed = true;
    }
    if typed {
        play_sfx("type");
    }
    if keys.just_pressed(KeyCode::Enter) && WorldName::parse(&name.0).is_ok() {
        play_sfx("confirm");
        next_state.set(AppState::InWorld);
    }
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}

fn on_menu_button(
    activate: On<Activate>,
    buttons: Query<&MenuButton>,
    name: Res<PreviewWorldName>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    match *button {
        MenuButton::Enter if WorldName::parse(&name.0).is_ok() => {
            play_sfx("confirm");
            next_state.set(AppState::InWorld);
        }
        MenuButton::Exit => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn reset_offline_state(
    world: &mut WorldState,
    player: &mut PlayerView,
    inventory: &mut InventoryState,
    name: &str,
) {
    let _ = world.reset(name, PREVIEW_GENERATION);
    player.state = PlayerState::spawn();
    *inventory = InventoryState::default();
}

fn enter_world(
    mut commands: Commands,
    name: Res<PreviewWorldName>,
    mut world: ResMut<WorldState>,
    mut player: ResMut<PlayerView>,
    mut inventory: ResMut<InventoryState>,
) {
    reset_offline_state(&mut world, &mut player, &mut inventory, &name.0);
    commands
        .spawn((
            OfflineHud,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                left: Val::Px(16.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.08, 0.15, 0.78)),
        ))
        .with_child((
            Text::new(format!(
                "{}  |  OFFLINE PREVIEW  |  WASD/Arrows move  |  Space jump  |  LMB break  |  RMB place  |  1-9 hotbar  |  R reset  |  Esc menu",
                name.0
            )),
            text_style(13.0, TEXT_MAIN),
        ));
}

fn leave_world(mut commands: Commands, hud: Query<Entity, With<OfflineHud>>) {
    for entity in &hud {
        commands.entity(entity).despawn();
    }
}

fn world_controls(
    keys: Res<ButtonInput<KeyCode>>,
    name: Res<PreviewWorldName>,
    mut next_state: ResMut<NextState<AppState>>,
    mut world: ResMut<WorldState>,
    mut player: ResMut<PlayerView>,
    mut inventory: ResMut<InventoryState>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::Menu);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        reset_offline_state(&mut world, &mut player, &mut inventory, &name.0);
    }
}
