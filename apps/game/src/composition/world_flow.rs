use bevy::prelude::*;
use game_core::{PLAYER_METADATA, PlayerState, TileBounds};
use game_protocol::{LAYER_FOREGROUND, WORLD_HEIGHT, WORLD_WIDTH};

use crate::features::inventory::InventoryState;
use crate::features::player::PlayerView;
use crate::features::world::{TILE_SIZE, WorldState};
use crate::shared::audio::play_sfx;

const REACH_THICKNESS: f32 = 2.0;
const HOVER_THICKNESS: f32 = 3.0;
const REACH_COLOR: Color = Color::srgba(0.98, 0.78, 0.32, 0.55);
const HOVER_COLOR: Color = Color::srgba(1.0, 0.98, 0.92, 0.95);
const HOVER_FILL_COLOR: Color = Color::srgba(1.0, 0.98, 0.92, 0.16);

#[derive(Component, Clone, Copy)]
pub(super) struct OverlayEdge {
    set: OverlaySet,
    edge: u8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum OverlaySet {
    Reach,
    Hover,
}

#[derive(Component)]
pub(super) struct HoverFill;

#[derive(Clone, Copy)]
struct PixelRect {
    center: Vec2,
    width: f32,
    height: f32,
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

fn pixel_rect(bounds: TileBounds) -> PixelRect {
    let left = bounds.min_x as f32 * TILE_SIZE;
    let right = (bounds.max_x + 1) as f32 * TILE_SIZE;
    let top = (WORLD_HEIGHT as f32 - bounds.min_y as f32) * TILE_SIZE;
    let bottom = (WORLD_HEIGHT as f32 - (bounds.max_y + 1) as f32) * TILE_SIZE;
    PixelRect {
        center: Vec2::new((left + right) * 0.5, (top + bottom) * 0.5),
        width: right - left,
        height: top - bottom,
    }
}

fn tile_rect(x: u16, y: u16) -> PixelRect {
    pixel_rect(TileBounds {
        min_x: i32::from(x),
        max_x: i32::from(x),
        min_y: i32::from(y),
        max_y: i32::from(y),
    })
}

pub(super) fn spawn_hover_edges(mut commands: Commands) {
    for (set, color, z) in [
        (OverlaySet::Reach, REACH_COLOR, 2.0),
        (OverlaySet::Hover, HOVER_COLOR, 2.2),
    ] {
        for edge in 0..4 {
            commands.spawn((
                OverlayEdge { set, edge },
                Sprite::from_color(color, Vec2::ZERO),
                Transform::from_xyz(0.0, 0.0, z),
                Visibility::Hidden,
            ));
        }
    }
    commands.spawn((
        HoverFill,
        Sprite::from_color(HOVER_FILL_COLOR, Vec2::ZERO),
        Transform::from_xyz(0.0, 0.0, 2.1),
        Visibility::Hidden,
    ));
}

pub(super) fn despawn_hover_edges(
    mut commands: Commands,
    edges: Query<Entity, Or<(With<OverlayEdge>, With<HoverFill>)>>,
) {
    for entity in &edges {
        commands.entity(entity).despawn();
    }
}

pub(super) fn update_hover_edges(
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    player: Res<PlayerView>,
    mut edges: Query<
        (&OverlayEdge, &mut Sprite, &mut Transform, &mut Visibility),
        Without<HoverFill>,
    >,
    mut fills: Query<(&mut Sprite, &mut Transform, &mut Visibility), With<HoverFill>>,
) {
    let reach_bounds = clamped_reach(&player.state);
    let reach_rect = reach_bounds.map(pixel_rect);
    let hover_rect = cursor_tile(&windows, &cameras)
        .filter(|&(x, y)| reach_bounds.is_some_and(|bounds| bounds.contains(x, y)))
        .map(|(x, y)| tile_rect(x, y));

    for (overlay, mut sprite, mut transform, mut visibility) in &mut edges {
        let (rect, thickness) = match overlay.set {
            OverlaySet::Reach => (reach_rect, REACH_THICKNESS),
            OverlaySet::Hover => (hover_rect, HOVER_THICKNESS),
        };
        let Some(rect) = rect else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let (offset, size) = match overlay.edge {
            0 => (
                Vec2::new(0.0, rect.height * 0.5 - thickness * 0.5),
                Vec2::new(rect.width, thickness),
            ),
            1 => (
                Vec2::new(0.0, -(rect.height * 0.5 - thickness * 0.5)),
                Vec2::new(rect.width, thickness),
            ),
            2 => (
                Vec2::new(-(rect.width * 0.5 - thickness * 0.5), 0.0),
                Vec2::new(thickness, rect.height),
            ),
            _ => (
                Vec2::new(rect.width * 0.5 - thickness * 0.5, 0.0),
                Vec2::new(thickness, rect.height),
            ),
        };
        transform.translation.x = rect.center.x + offset.x;
        transform.translation.y = rect.center.y + offset.y;
        sprite.custom_size = Some(size);
        *visibility = Visibility::Visible;
    }

    for (mut sprite, mut transform, mut visibility) in &mut fills {
        let Some(rect) = hover_rect else {
            *visibility = Visibility::Hidden;
            continue;
        };
        transform.translation.x = rect.center.x;
        transform.translation.y = rect.center.y;
        sprite.custom_size = Some(Vec2::new(rect.width, rect.height));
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
