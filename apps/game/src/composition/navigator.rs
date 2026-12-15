use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::text::FontSize;
use game_core::{MAX_WORLD_NAME_LEN, PlayerState, WorldName};

use crate::features::inventory::InventoryState;
use crate::features::player::PlayerView;
use crate::features::world::WorldState;

pub const PREVIEW_GENERATION: u64 = 1;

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

#[derive(Component)]
struct OfflineHud;

pub struct NavigatorPlugin;

impl Plugin for NavigatorPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .init_resource::<PreviewWorldName>()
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
                row_gap: Val::Px(16.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.04, 0.06, 0.1)),
            GlobalZIndex(10),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(menu_text(&PreviewWorldName::default().0)),
                TextFont {
                    font_size: FontSize::Px(22.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                MenuText,
            ));
        });
}

fn despawn_menu(mut commands: Commands, roots: Query<Entity, With<MenuRoot>>) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}

fn menu_text(name: &str) -> String {
    format!(
        "BLOCKFOLK — OFFLINE PREVIEW\n\nNot connected to Solana. Local test items only.\nWorld name: {name}_\n\nType A-Z / 0-9 to rename  •  Enter: enter world  •  Esc: exit"
    )
}

fn menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut keyboard: MessageReader<KeyboardInput>,
    mut name: ResMut<PreviewWorldName>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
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
                }
            }
        }
    }
    if keys.just_pressed(KeyCode::Backspace) {
        name.0.pop();
    }
    if keys.just_pressed(KeyCode::Enter) && WorldName::parse(&name.0).is_ok() {
        next_state.set(AppState::InWorld);
    }
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}

fn update_menu_text(name: Res<PreviewWorldName>, mut texts: Query<&mut Text, With<MenuText>>) {
    if !name.is_changed() {
        return;
    }
    let label = menu_text(&name.0);
    for mut text in &mut texts {
        text.0 = label.clone();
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
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(
                    "OFFLINE PREVIEW — local only  •  WASD/Arrows move  •  Space jump  •  LMB break  •  RMB place  •  1-9 hotbar  •  R reset  •  Esc menu",
                ),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.9, 1.0)),
            ));
        });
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
