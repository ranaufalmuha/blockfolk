#![cfg_attr(not(test), no_std)]

extern crate alloc;

mod chunk;
mod inventory;
mod metadata;
mod movement;
mod names;
mod rules;
mod world;

pub use chunk::{Chunk, global_coords, local_index};
pub use inventory::{Inventory, InventoryError, ItemStack};
pub use metadata::{
    BlockMetadata, CROP_HITS_TO_BREAK, DIRT_BLOCK, DIRT_CROP_GROW_TICKS,
    DIRT_CROP_HARVEST_BLOCK_ITEM, DIRT_CROP_HARVEST_BLOCK_QTY, DIRT_CROP_HARVEST_SEED_ITEM,
    DIRT_CROP_HARVEST_SEED_QTY, DIRT_CROP_SPROUT_TICKS, DIRT_SEED_DROP_CHANCE_PERCENT,
    DIRT_SEED_METADATA, LAVA_BLOCK, ROCK_BLOCK, SIMULATION_HZ, SeedMetadata, block_metadata,
    dirt_crop_tile, is_farmable_tile, seed_metadata,
};
pub use movement::{
    FIXED_ONE, GRAVITY, JUMP_VELOCITY, MAX_FALL_SPEED, MAX_SUBSTEP, MOVE_SPEED, MovementInput,
    PLAYER_HALF_WIDTH, PLAYER_HEIGHT, PLAYER_METADATA, PLAYER_REACH_DOWN, PLAYER_REACH_SIDE,
    PLAYER_REACH_UP, PLAYER_WIDTH, PlayerMetadata, PlayerState, TileBounds, collides,
};
pub use names::{MAX_WORLD_NAME_LEN, NameError, WorldName, world_id, world_seed};
pub use rules::{
    ACTION_COOLDOWN_TICKS, ActionError, BreakDrop, HitResult, hit_block, place_block,
    plant_dirt_seed, seed_drop_roll, tick_action_cooldown,
};
pub use world::{GENERATOR_VERSION, PlantedCrop, SPAWN_X, SPAWN_Y, World, is_protected};

use game_protocol::{CHUNK_SIDE, CHUNKS_X, CHUNKS_Y, WORLD_HEIGHT, WORLD_WIDTH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChunkLocation {
    pub x: u16,
    pub y: u16,
    pub cell: u16,
}

pub fn tile_in_bounds(x: u16, y: u16) -> bool {
    x < WORLD_WIDTH && y < WORLD_HEIGHT
}

pub fn chunk_location(x: u16, y: u16) -> Option<ChunkLocation> {
    if !tile_in_bounds(x, y) {
        return None;
    }
    let chunk_x = x / CHUNK_SIDE;
    let chunk_y = y / CHUNK_SIDE;
    (chunk_x < CHUNKS_X && chunk_y < CHUNKS_Y).then_some(ChunkLocation {
        x: chunk_x,
        y: chunk_y,
        cell: (y % CHUNK_SIDE) * CHUNK_SIDE + x % CHUNK_SIDE,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_valid_tile_maps_to_a_chunk_cell() {
        for y in 0..WORLD_HEIGHT {
            for x in 0..WORLD_WIDTH {
                let location = chunk_location(x, y).expect("valid tile");
                assert!(location.x < CHUNKS_X);
                assert!(location.y < CHUNKS_Y);
                assert!(location.cell < CHUNK_SIDE * CHUNK_SIDE);
            }
        }
    }

    #[test]
    fn last_tile_maps_to_last_chunk() {
        assert_eq!(
            chunk_location(WORLD_WIDTH - 1, WORLD_HEIGHT - 1),
            Some(ChunkLocation {
                x: CHUNKS_X - 1,
                y: CHUNKS_Y - 1,
                cell: ((WORLD_HEIGHT - 1) % CHUNK_SIDE) * CHUNK_SIDE
                    + (WORLD_WIDTH - 1) % CHUNK_SIDE,
            })
        );
    }

    #[test]
    fn out_of_bounds_tiles_are_rejected() {
        assert_eq!(chunk_location(WORLD_WIDTH, 0), None);
        assert_eq!(chunk_location(0, WORLD_HEIGHT), None);
    }

    #[test]
    fn map_has_104_chunks() {
        let chunks = (0..CHUNKS_X)
            .flat_map(|x| (0..CHUNKS_Y).map(move |y| (x, y)))
            .count();
        assert_eq!(chunks, 104);
    }
}
