use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::ui_widgets::Button;
use game_core::{
    ActionError, FIXED_ONE, HitResult, PLAYER_HEIGHT, PLAYER_METADATA, PLAYER_REACH_DOWN,
    PLAYER_REACH_SIDE, PLAYER_REACH_UP, PLAYER_WIDTH, PlayerState, SPAWN_X, SPAWN_Y, TileBounds,
    is_protected, seed_metadata,
};
use game_protocol::{
    ITEM_DIRT, ITEM_DIRT_SEED, ITEM_LAVA, ITEM_ROCK, LAYER_BACKGROUND, LAYER_FOREGROUND, TILE_AIR,
    TILE_CROP_GROWING, TILE_CROP_MATURE, TILE_CROP_SPROUT, TILE_DIRT, TILE_DOOR, TILE_LAVA,
    TILE_ROCK, WORLD_HEIGHT, WORLD_WIDTH,
};

use super::navigator::AppState;

use crate::features::inventory::{DIRT_SEED_TEXTURE, InventoryState};
use crate::features::player::PlayerView;
use crate::features::world::{
    DIRT_DROP_TEXTURE, LAVA_DROP_TEXTURE, ROCK_DROP_TEXTURE, TILE_SIZE, WorldState,
    tile_world_position,
};
use crate::shared::audio::play_sfx;

const REACH_CELL_COUNT: usize =
    ((PLAYER_REACH_SIDE * 2 + 1) * (PLAYER_REACH_UP + PLAYER_REACH_DOWN + 1)) as usize;
const REACH_CELL_SIZE: f32 = TILE_SIZE - 2.0;
const REACH_CELL_COLOR: Color = Color::srgba(1.0, 0.98, 0.92, 0.0025);
const HOVER_THICKNESS: f32 = 2.5;
const HOVER_COLOR: Color = Color::srgba(1.0, 0.98, 0.92, 0.9);
const HOVER_PROTECTED_COLOR: Color = Color::srgba(1.0, 0.4, 0.35, 0.85);
const HOVER_FILL_COLOR: Color = Color::srgba(1.0, 0.98, 0.92, 0.05);
const HOVER_PROTECTED_FILL_COLOR: Color = Color::srgba(1.0, 0.4, 0.35, 0.03);
const HOVER_DOOR_COLOR: Color = Color::srgba(0.45, 0.98, 0.68, 0.95);
const HOVER_DOOR_FILL_COLOR: Color = Color::srgba(0.45, 0.98, 0.68, 0.08);
const HOVER_DOOR_FAR_COLOR: Color = Color::srgba(1.0, 0.86, 0.38, 0.85);
const HOVER_DOOR_FAR_FILL_COLOR: Color = Color::srgba(1.0, 0.86, 0.38, 0.04);
const DROP_SIZE: f32 = 16.0;
const DROP_PICKUP_DELAY: f32 = 0.35;
const DROP_PICKUP_PAD: f32 = 8.0;
const PIXELS_PER_UNIT: f32 = TILE_SIZE / FIXED_ONE as f32;

#[derive(Component)]
pub(super) struct ReachCell(u8);

#[derive(Component)]
pub(super) struct HoverEdge(u8);

#[derive(Component)]
pub(super) struct HoverFill;

#[derive(Resource, Default)]
pub struct ActionToast {
    message: String,
    remaining: f32,
}

#[derive(Component)]
pub(super) struct ActionToastRoot;

#[derive(Component)]
pub(super) struct ActionToastText;

#[derive(Component)]
pub(super) struct GroundDrop {
    item: u16,
    quantity: u16,
    age: f32,
    epoch: u64,
    base: Vec2,
    phase: f32,
}

fn drop_texture(item: u16) -> Option<&'static str> {
    match item {
        ITEM_DIRT => Some(DIRT_DROP_TEXTURE),
        ITEM_ROCK => Some(ROCK_DROP_TEXTURE),
        ITEM_LAVA => Some(LAVA_DROP_TEXTURE),
        ITEM_DIRT_SEED => Some(DIRT_SEED_TEXTURE),
        _ => None,
    }
}

fn spawn_drop(
    commands: &mut Commands,
    assets: &AssetServer,
    position: Vec2,
    item: u16,
    quantity: u16,
    epoch: u64,
) {
    let Some(texture) = drop_texture(item) else {
        return;
    };
    let phase = position.x * 0.09 + position.y * 0.13 + f32::from(item) * 0.7;
    commands.spawn((
        GroundDrop {
            item,
            quantity,
            age: 0.0,
            epoch,
            base: position,
            phase,
        },
        Sprite {
            image: assets.load(texture),
            custom_size: Some(Vec2::splat(DROP_SIZE)),
            ..default()
        },
        Transform::from_xyz(position.x, position.y, 1.5),
    ));
}

fn is_in_front_of_door(player: &PlayerState) -> bool {
    player.tile_position() == (i32::from(SPAWN_X), i32::from(SPAWN_Y - 1))
}

fn block_sound(tile: u16, broken: bool) -> Option<&'static str> {
    let (hit, brk) = match tile {
        TILE_DIRT => ("hit_dirt", "break_dirt"),
        TILE_ROCK => ("hit_rock", "break_rock"),
        TILE_LAVA => ("hit_lava", "break_lava"),
        TILE_CROP_SPROUT | TILE_CROP_GROWING | TILE_CROP_MATURE => ("hit_crop", "break_crop"),
        _ => return None,
    };
    Some(if broken { brk } else { hit })
}

fn cursor_over_ui(hover: Option<&HoverMap>, buttons: &Query<(), With<Button>>) -> bool {
    hover
        .and_then(|map| map.get(&PointerId::Mouse))
        .is_some_and(|hits| hits.keys().any(|entity| buttons.contains(*entity)))
}

fn cursor_tile(
    windows: &Query<&Window>,
    cameras: &Query<(&Camera, &GlobalTransform), With<Camera2d>>,
) -> Option<(u16, u16)> {
    let window = windows.single().ok()?;
    let cursor = window.cursor_position()?;
    let (camera, camera_transform) = cameras.single().ok()?;
    let world_pos = camera.viewport_to_world_2d(camera_transform, cursor).ok()?;
    let tile_x = (world_pos.x / TILE_SIZE).floor();
    let tile_y = (world_pos.y / TILE_SIZE).floor();
    let row_from_top = (WORLD_HEIGHT as f32 - 1.0) - tile_y;
    if tile_x < 0.0 || row_from_top < 0.0 {
        return None;
    }
    let tx = tile_x as u16;
    let ty = row_from_top as u16;
    (tx < WORLD_WIDTH && ty < WORLD_HEIGHT).then_some((tx, ty))
}

fn clamped_reach(state: &PlayerState) -> Option<TileBounds> {
    let bounds = state.reach_bounds(&PLAYER_METADATA);
    let min_x = bounds.min_x.max(0);
    let max_x = bounds.max_x.min(i32::from(WORLD_WIDTH) - 1);
    let min_y = bounds.min_y.max(0);
    let max_y = bounds.max_y.min(i32::from(WORLD_HEIGHT) - 1);
    (min_x <= max_x && min_y <= max_y).then_some(TileBounds {
        min_x,
        max_x,
        min_y,
        max_y,
    })
}

fn tile_center(x: i32, y: i32) -> Vec2 {
    Vec2::new(
        x as f32 * TILE_SIZE + TILE_SIZE * 0.5,
        (WORLD_HEIGHT as f32 - 1.0 - y as f32) * TILE_SIZE + TILE_SIZE * 0.5,
    )
}

pub(super) fn spawn_hover_edges(mut commands: Commands) {
    for index in 0..REACH_CELL_COUNT {
        commands.spawn((
            ReachCell(index as u8),
            Sprite::from_color(REACH_CELL_COLOR, Vec2::splat(REACH_CELL_SIZE)),
            Transform::from_xyz(0.0, 0.0, 0.5),
            Visibility::Hidden,
        ));
    }
    for edge in 0..4 {
        commands.spawn((
            HoverEdge(edge),
            Sprite::from_color(HOVER_COLOR, Vec2::ZERO),
            Transform::from_xyz(0.0, 0.0, 2.2),
            Visibility::Hidden,
        ));
    }
    commands.spawn((
        HoverFill,
        Sprite::from_color(HOVER_FILL_COLOR, Vec2::splat(REACH_CELL_SIZE)),
        Transform::from_xyz(0.0, 0.0, 2.1),
        Visibility::Hidden,
    ));
    commands.insert_resource(ActionToast::default());
    commands
        .spawn((
            ActionToastRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                top: Val::Px(48.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(6),
        ))
        .with_child((
            ActionToastText,
            Text::new(""),
            TextFont {
                font_size: FontSize::Px(16.0),
                ..default()
            },
            TextColor(Color::srgb(1.0, 0.92, 0.6)),
            TextShadow {
                offset: Vec2::new(0.0, 2.0),
                color: Color::srgba(0.05, 0.03, 0.02, 0.9),
            },
            Visibility::Hidden,
        ));
}

pub(super) fn despawn_hover_edges(
    mut commands: Commands,
    entities: Query<
        Entity,
        Or<(
            With<ReachCell>,
            With<HoverEdge>,
            With<HoverFill>,
            With<GroundDrop>,
            With<ActionToastRoot>,
            With<ActionToastText>,
        )>,
    >,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}

pub(super) fn update_hover_edges(
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    hover_map: Option<Res<HoverMap>>,
    buttons: Query<(), With<Button>>,
    world: Res<WorldState>,
    player: Res<PlayerView>,
    mut cells: Query<
        (&ReachCell, &mut Sprite, &mut Transform, &mut Visibility),
        (Without<HoverEdge>, Without<HoverFill>),
    >,
    mut edges: Query<
        (&HoverEdge, &mut Sprite, &mut Transform, &mut Visibility),
        (Without<ReachCell>, Without<HoverFill>),
    >,
    mut fills: Query<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (With<HoverFill>, Without<ReachCell>, Without<HoverEdge>),
    >,
) {
    let reach_bounds = clamped_reach(&player.state);

    for (cell, mut sprite, mut transform, mut visibility) in &mut cells {
        let Some(bounds) = reach_bounds else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let width = (bounds.max_x - bounds.min_x + 1) as usize;
        let height = (bounds.max_y - bounds.min_y + 1) as usize;
        let index = cell.0 as usize;
        let row = index / width;
        let col = index % width;
        if row >= height {
            *visibility = Visibility::Hidden;
            continue;
        }
        let center = tile_center(bounds.min_x + col as i32, bounds.min_y + row as i32);
        transform.translation.x = center.x;
        transform.translation.y = center.y;
        sprite.custom_size = Some(Vec2::splat(REACH_CELL_SIZE));
        *visibility = Visibility::Visible;
    }

    let hover = cursor_tile(&windows, &cameras)
        .filter(|&(x, y)| reach_bounds.is_some_and(|bounds| bounds.contains(x, y)))
        .filter(|_| !cursor_over_ui(hover_map.as_deref(), &buttons));
    let protected = hover.is_some_and(|(x, y)| is_protected(x, y));
    let door = hover.is_some_and(|(x, y)| {
        world.tile_at(LAYER_BACKGROUND, x, y) == Some(TILE_DOOR)
            && world.tile_at(LAYER_FOREGROUND, x, y) == Some(TILE_AIR)
    });
    let near_door = is_in_front_of_door(&player.state);
    let (edge_color, fill_color) = if door && near_door {
        (HOVER_DOOR_COLOR, HOVER_DOOR_FILL_COLOR)
    } else if door {
        (HOVER_DOOR_FAR_COLOR, HOVER_DOOR_FAR_FILL_COLOR)
    } else if protected {
        (HOVER_PROTECTED_COLOR, HOVER_PROTECTED_FILL_COLOR)
    } else {
        (HOVER_COLOR, HOVER_FILL_COLOR)
    };

    for (edge, mut sprite, mut transform, mut visibility) in &mut edges {
        let Some((tx, ty)) = hover else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let center = tile_center(i32::from(tx), i32::from(ty));
        let half = TILE_SIZE * 0.5;
        let (offset, size) = match edge.0 {
            0 => (
                Vec2::new(0.0, half - HOVER_THICKNESS * 0.5),
                Vec2::new(TILE_SIZE, HOVER_THICKNESS),
            ),
            1 => (
                Vec2::new(0.0, -(half - HOVER_THICKNESS * 0.5)),
                Vec2::new(TILE_SIZE, HOVER_THICKNESS),
            ),
            2 => (
                Vec2::new(-(half - HOVER_THICKNESS * 0.5), 0.0),
                Vec2::new(HOVER_THICKNESS, TILE_SIZE),
            ),
            _ => (
                Vec2::new(half - HOVER_THICKNESS * 0.5, 0.0),
                Vec2::new(HOVER_THICKNESS, TILE_SIZE),
            ),
        };
        transform.translation.x = center.x + offset.x;
        transform.translation.y = center.y + offset.y;
        sprite.color = edge_color;
        sprite.custom_size = Some(size);
        *visibility = Visibility::Visible;
    }

    for (mut sprite, mut transform, mut visibility) in &mut fills {
        let Some((tx, ty)) = hover else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let center = tile_center(i32::from(tx), i32::from(ty));
        transform.translation.x = center.x;
        transform.translation.y = center.y;
        sprite.color = fill_color;
        sprite.custom_size = Some(Vec2::splat(REACH_CELL_SIZE));
        *visibility = Visibility::Visible;
    }
}

fn error_message(error: ActionError, breaking: bool) -> &'static str {
    match error {
        ActionError::OutOfBounds | ActionError::InvalidLayer => "Can't build there",
        ActionError::Protected => "Door and bedrock can't be broken",
        ActionError::Empty => {
            if breaking {
                "Nothing to break"
            } else {
                "Tile is occupied"
            }
        }
        ActionError::UnsupportedTile => "Can't break that",
        ActionError::OutOfReach => "Out of reach",
        ActionError::Cooldown => "Slow down",
        ActionError::NoItem => "Select an item in the hotbar",
        ActionError::Collision => "You're standing there",
        ActionError::NotSeed => "Select Dirt Seed to plant",
        ActionError::Occupied => "Tile is occupied or blocked",
        ActionError::NotGrounded => "Plant needs background Dirt below",
        ActionError::Inventory(_) => "Inventory is full",
    }
}

fn flash_toast(toast: &mut ActionToast, message: &str) {
    toast.message.clear();
    toast.message.push_str(message);
    toast.remaining = 1.6;
}

pub(super) fn update_action_toast(
    time: Res<Time>,
    mut toast: ResMut<ActionToast>,
    mut texts: Query<(&mut Text, &mut Visibility), With<ActionToastText>>,
) {
    if toast.remaining > 0.0 {
        toast.remaining = (toast.remaining - time.delta_secs()).max(0.0);
        if toast.remaining == 0.0 {
            toast.message.clear();
        }
    }
    for (mut text, mut visibility) in &mut texts {
        if text.0 != toast.message {
            text.0 = toast.message.clone();
        }
        *visibility = if toast.remaining > 0.0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

pub fn handle_block_actions(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    hover_map: Option<Res<HoverMap>>,
    buttons: Query<(), With<Button>>,
    mut world: ResMut<WorldState>,
    mut inventory: ResMut<InventoryState>,
    player: Res<PlayerView>,
    assets: Res<AssetServer>,
    mut commands: Commands,
    mut toast: ResMut<ActionToast>,
    mut next_state: ResMut<NextState<AppState>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let near_door = is_in_front_of_door(&player.state);
    if near_door && toast.remaining == 0.0 {
        flash_toast(&mut toast, "Click door or press E to exit");
    }
    if keys.just_pressed(KeyCode::KeyE) {
        if near_door {
            play_sfx("confirm");
            flash_toast(&mut toast, "Leaving world...");
            next_state.set(AppState::SearchWorld);
        } else {
            flash_toast(&mut toast, "Stand in front of the door to exit");
        }
        return;
    }
    let use_click = mouse.just_pressed(MouseButton::Left) || mouse.just_pressed(MouseButton::Right);
    if !use_click {
        return;
    }
    if cursor_over_ui(hover_map.as_deref(), &buttons) {
        return;
    }
    let Some((tx, ty)) = cursor_tile(&windows, &cameras) else {
        return;
    };
    let foreground = world.tile_at(LAYER_FOREGROUND, tx, ty).unwrap_or(TILE_AIR);
    if world.tile_at(LAYER_BACKGROUND, tx, ty) == Some(TILE_DOOR) && foreground == TILE_AIR {
        if near_door {
            play_sfx("confirm");
            flash_toast(&mut toast, "Leaving world...");
            next_state.set(AppState::SearchWorld);
        } else {
            flash_toast(&mut toast, "Stand in front of the door to exit");
        }
        return;
    }
    if inventory.hand_active() {
        // Hand targets foreground first, then background when the foreground is empty.
        let target_layer = if foreground == TILE_AIR {
            LAYER_BACKGROUND
        } else {
            LAYER_FOREGROUND
        };
        let target_tile = world.tile_at(target_layer, tx, ty).unwrap_or(TILE_AIR);
        let result = world.hit_block_at(&player.state, target_layer, tx, ty);
        if let Err(error) = result {
            flash_toast(&mut toast, error_message(error, true));
        }
        match result {
            Ok(HitResult::Broken(drop)) => {
                if let Some(cue) = block_sound(target_tile, true) {
                    play_sfx(cue);
                }
                let center = tile_world_position(tx, ty);
                let epoch = world.epoch();
                if drop.seed_item.is_some() {
                    spawn_drop(
                        &mut commands,
                        &assets,
                        center + Vec2::new(-6.0, 0.0),
                        drop.item,
                        drop.quantity,
                        epoch,
                    );
                } else {
                    spawn_drop(
                        &mut commands,
                        &assets,
                        center,
                        drop.item,
                        drop.quantity,
                        epoch,
                    );
                }
                if let Some(seed) = drop.seed_item {
                    spawn_drop(
                        &mut commands,
                        &assets,
                        center + Vec2::new(6.0, 0.0),
                        seed,
                        drop.seed_quantity,
                        epoch,
                    );
                }
            }
            Ok(HitResult::Progress { .. }) => {
                if let Some(cue) = block_sound(target_tile, false) {
                    play_sfx(cue);
                }
            }
            Err(_) => {}
        }
    } else {
        let selected = inventory.selected_stack().item;
        let planting = seed_metadata(selected).is_some_and(|seed| seed.grow_time_seconds > 0);
        let result = if planting {
            world.plant_dirt_seed_at(inventory.inventory_mut(), &player.state, tx, ty)
        } else {
            world.place_block_at(
                inventory.inventory_mut(),
                &player.state,
                LAYER_FOREGROUND,
                tx,
                ty,
            )
        };
        match result {
            Ok(_) => {
                play_sfx("place");
                if planting {
                    flash_toast(&mut toast, "Planted Dirt Seed");
                }
            }
            Err(error) => flash_toast(&mut toast, error_message(error, false)),
        }
    }
}

pub(super) fn update_ground_drops(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<WorldState>,
    player: Res<PlayerView>,
    mut inventory: ResMut<InventoryState>,
    mut drops: Query<(Entity, &mut GroundDrop, &mut Transform)>,
) {
    let delta = time.delta_secs();
    let player_left = player.state.x as f32 * PIXELS_PER_UNIT;
    let player_right = (player.state.x + PLAYER_WIDTH) as f32 * PIXELS_PER_UNIT;
    let player_top =
        WORLD_HEIGHT as f32 * TILE_SIZE - (player.state.y + PLAYER_HEIGHT) as f32 * PIXELS_PER_UNIT;
    let player_bottom = WORLD_HEIGHT as f32 * TILE_SIZE - player.state.y as f32 * PIXELS_PER_UNIT;

    for (entity, mut drop, mut transform) in &mut drops {
        if drop.epoch != world.epoch() {
            commands.entity(entity).despawn();
            continue;
        }
        drop.age += delta;
        let bob = (time.elapsed_secs() * 3.2 + drop.phase).sin() * 2.0;
        transform.translation.x = drop.base.x;
        transform.translation.y = drop.base.y + bob;
        if drop.age < DROP_PICKUP_DELAY {
            continue;
        }
        let pos = drop.base;
        let overlaps = pos.x >= player_left - DROP_PICKUP_PAD
            && pos.x <= player_right + DROP_PICKUP_PAD
            && pos.y >= player_top - DROP_PICKUP_PAD
            && pos.y <= player_bottom + DROP_PICKUP_PAD;
        if overlaps
            && inventory
                .inventory_mut()
                .add(drop.item, drop.quantity)
                .is_ok()
        {
            commands.entity(entity).despawn();
            play_sfx("type");
        }
    }
}
