#![cfg_attr(not(test), no_std)]

pub const PROTOCOL_VERSION: u8 = 1;

pub const WORLD_WIDTH: u16 = 100;
pub const WORLD_HEIGHT: u16 = 60;
pub const CHUNK_SIDE: u16 = 8;
pub const CHUNKS_X: u16 = 13;
pub const CHUNKS_Y: u16 = 8;
pub const MAX_PLAYERS: u8 = 100;

pub const TILE_AIR: u16 = 0;
pub const TILE_DIRT: u16 = 1;
pub const TILE_ROCK: u16 = 2;
pub const TILE_LAVA: u16 = 3;
pub const TILE_BOUNDARY: u16 = 4;
