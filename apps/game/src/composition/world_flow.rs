use bevy::prelude::*;
use game_protocol::{LAYER_FOREGROUND, WORLD_HEIGHT, WORLD_WIDTH};

use crate::features::inventory::InventoryState;
use crate::features::player::PlayerView;
use crate::features::world::{TILE_SIZE, WorldState};
use crate::shared::audio::play_sfx;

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
    let Ok(window) = windows.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok((camera, camera_transform)) = cameras.single() else {
        return;
    };
    let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor) else {
        return;
    };
    let tile_x = (world_pos.x / TILE_SIZE).floor();
    let tile_y = (world_pos.y / TILE_SIZE).floor();
    let row_from_top = (WORLD_HEIGHT as f32 - 1.0) - tile_y;
    if tile_x < 0.0 || row_from_top < 0.0 {
        return;
    }
    let tx = tile_x as u16;
    let ty = row_from_top as u16;
    if tx >= WORLD_WIDTH || ty >= WORLD_HEIGHT {
        return;
    }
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
