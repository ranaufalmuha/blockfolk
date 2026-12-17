use bevy::prelude::*;
use game_core::{
    PLAYER_METADATA, PLAYER_REACH_DOWN, PLAYER_REACH_SIDE, PLAYER_REACH_UP, PlayerState,
    TileBounds, is_protected,
};
use game_protocol::{LAYER_FOREGROUND, WORLD_HEIGHT, WORLD_WIDTH};

use crate::features::inventory::InventoryState;
use crate::features::player::PlayerView;
use crate::features::world::{TILE_SIZE, WorldState};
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

#[derive(Component)]
pub(super) struct ReachCell(u8);

#[derive(Component)]
pub(super) struct HoverEdge(u8);

#[derive(Component)]
pub(super) struct HoverFill;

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
}

pub(super) fn despawn_hover_edges(
    mut commands: Commands,
    entities: Query<Entity, Or<(With<ReachCell>, With<HoverEdge>, With<HoverFill>)>>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}

pub(super) fn update_hover_edges(
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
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
        .filter(|&(x, y)| reach_bounds.is_some_and(|bounds| bounds.contains(x, y)));
    let protected = hover.is_some_and(|(x, y)| is_protected(x, y));
    let edge_color = if protected {
        HOVER_PROTECTED_COLOR
    } else {
        HOVER_COLOR
    };
    let fill_color = if protected {
        HOVER_PROTECTED_FILL_COLOR
    } else {
        HOVER_FILL_COLOR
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

pub fn handle_block_actions(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut world: ResMut<WorldState>,
    mut inventory: ResMut<InventoryState>,
    player: Res<PlayerView>,
) {
    let break_click = mouse.just_pressed(MouseButton::Left);
    let place_click = mouse.just_pressed(MouseButton::Right);
    if !break_click && !place_click {
        return;
    }
    let Some((tx, ty)) = cursor_tile(&windows, &cameras) else {
        return;
    };
    if break_click {
        if world
            .break_block_at(
                inventory.inventory_mut(),
                &player.state,
                LAYER_FOREGROUND,
                tx,
                ty,
            )
            .is_ok()
        {
            play_sfx("break");
        }
    } else if world
        .place_block_at(
            inventory.inventory_mut(),
            &player.state,
            LAYER_FOREGROUND,
            tx,
            ty,
        )
        .is_ok()
    {
        play_sfx("place");
    }
}
