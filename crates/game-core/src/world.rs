use alloc::vec;
use alloc::vec::Vec;

use game_protocol::{
    LAYER_BACKGROUND, LAYER_FOREGROUND, TILE_AIR, TILE_BOUNDARY, TILE_DIRT, TILE_LAVA, TILE_ROCK,
    WORLD_HEIGHT, WORLD_WIDTH,
};

use crate::names::{NameError, WorldName, world_id, world_seed};

pub const GENERATOR_VERSION: u16 = 1;
pub const SPAWN_X: u16 = 50;
pub const SPAWN_Y: u16 = 38;

const MIN_SPAWN_X: u16 = 46;
const MAX_SPAWN_X: u16 = 54;
const MIN_SPAWN_Y: u16 = 31;
const MAX_SPAWN_Y: u16 = 38;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    name_hash: [u8; 32],
    generation_id: u64,
    generator_version: u16,
    seed: [u8; 32],
    foreground: Vec<u16>,
    background: Vec<u16>,
}

impl World {
    pub fn generate(name: &str, generation_id: u64) -> Result<Self, NameError> {
        let name = WorldName::parse(name)?;
        Ok(Self::generate_named(
            &name,
            generation_id,
            GENERATOR_VERSION,
        ))
    }

    pub fn generate_named(name: &WorldName, generation_id: u64, generator_version: u16) -> Self {
        let name_hash = world_id(name);
        let seed = world_seed(&name_hash, generation_id, generator_version);
        let mut world = Self {
            name_hash,
            generation_id,
            generator_version,
            seed,
            foreground: vec![TILE_AIR; (WORLD_WIDTH * WORLD_HEIGHT) as usize],
            background: vec![TILE_AIR; (WORLD_WIDTH * WORLD_HEIGHT) as usize],
        };
        for y in 0..WORLD_HEIGHT {
            for x in 0..WORLD_WIDTH {
                let fg = generate_foreground(&seed, x, y);
                let bg = generate_background(&seed, x, y, fg);
                world.set_unchecked(LAYER_FOREGROUND, x, y, fg);
                world.set_unchecked(LAYER_BACKGROUND, x, y, bg);
            }
        }
        world
    }

    pub fn name_hash(&self) -> &[u8; 32] {
        &self.name_hash
    }

    pub fn generation_id(&self) -> u64 {
        self.generation_id
    }

    pub fn generator_version(&self) -> u16 {
        self.generator_version
    }

    pub fn seed(&self) -> &[u8; 32] {
        &self.seed
    }

    pub fn tile(&self, layer: u8, x: u16, y: u16) -> Option<u16> {
        if layer > LAYER_BACKGROUND || x >= WORLD_WIDTH || y >= WORLD_HEIGHT {
            return None;
        }
        Some(self.slice(layer)[index(x, y)])
    }

    pub fn set_tile(&mut self, layer: u8, x: u16, y: u16, tile: u16) -> bool {
        if layer > LAYER_BACKGROUND || x >= WORLD_WIDTH || y >= WORLD_HEIGHT {
            return false;
        }
        self.set_unchecked(layer, x, y, tile);
        true
    }

    pub fn tiles(&self, layer: u8) -> &[u16] {
        if layer == LAYER_BACKGROUND {
            &self.background
        } else {
            &self.foreground
        }
    }

    fn slice(&self, layer: u8) -> &[u16] {
        if layer == LAYER_BACKGROUND {
            &self.background
        } else {
            &self.foreground
        }
    }

    fn set_unchecked(&mut self, layer: u8, x: u16, y: u16, tile: u16) {
        let idx = index(x, y);
        if layer == LAYER_BACKGROUND {
            self.background[idx] = tile;
        } else {
            self.foreground[idx] = tile;
        }
    }
}

fn index(x: u16, y: u16) -> usize {
    (y as usize) * (WORLD_WIDTH as usize) + x as usize
}

fn mix64(mut value: u64) -> u64 {
    value ^= value >> 30;
    value = value.wrapping_mul(0xbf58476d1ce4e5b9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94d049bb133111eb);
    value ^ (value >> 31)
}

fn tile_hash(seed: &[u8; 32], x: u16, y: u16, salt: u64) -> u64 {
    let words = seed
        .as_chunks::<8>()
        .0
        .iter()
        .fold(0u64, |acc, chunk| acc ^ u64::from_le_bytes(*chunk));
    let coord = (x as u64) | ((y as u64) << 16);
    mix64(words ^ coord.wrapping_mul(0x9e3779b97f4a7c15) ^ salt)
}

pub fn is_protected(x: u16, y: u16) -> bool {
    x == 0
        || x == WORLD_WIDTH - 1
        || y == WORLD_HEIGHT - 1
        || ((MIN_SPAWN_X..=MAX_SPAWN_X).contains(&x) && (MIN_SPAWN_Y..=MAX_SPAWN_Y).contains(&y))
}

fn generate_foreground(seed: &[u8; 32], x: u16, y: u16) -> u16 {
    if x == 0 || x == WORLD_WIDTH - 1 || y == WORLD_HEIGHT - 1 {
        return TILE_BOUNDARY;
    }
    if (MIN_SPAWN_X..=MAX_SPAWN_X).contains(&x) && (MIN_SPAWN_Y..=MAX_SPAWN_Y).contains(&y) {
        return if y == SPAWN_Y { TILE_DIRT } else { TILE_AIR };
    }
    let column_noise = (tile_hash(seed, x, 0, 1) % 9) as u16;
    let surface = 33 + column_noise;
    if y < surface {
        TILE_AIR
    } else if y == surface {
        TILE_DIRT
    } else {
        let h = tile_hash(seed, x, y, 2) % 100;
        if y > 52 && h < 12 {
            TILE_LAVA
        } else if h < 38 {
            TILE_DIRT
        } else {
            TILE_ROCK
        }
    }
}

fn generate_background(seed: &[u8; 32], x: u16, y: u16, foreground: u16) -> u16 {
    if foreground == TILE_AIR || foreground == TILE_BOUNDARY {
        return TILE_AIR;
    }
    let h = tile_hash(seed, x, y, 3) % 100;
    if h < 45 {
        TILE_AIR
    } else if h < 75 {
        TILE_DIRT
    } else if h < 96 {
        TILE_ROCK
    } else {
        TILE_LAVA
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;

    #[test]
    fn same_name_generation_is_bit_identical() {
        let a = World::generate(" blockfolk ", 7).unwrap();
        let b = World::generate("BLOCKFOLK", 7).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.seed(), b.seed());
    }

    #[test]
    fn generations_may_produce_different_terrain() {
        let a = World::generate("BLOCKFOLK", 1).unwrap();
        let b = World::generate("BLOCKFOLK", 2).unwrap();
        assert_ne!(a.seed(), b.seed());
        assert!(a.tiles(LAYER_FOREGROUND) != b.tiles(LAYER_FOREGROUND));
    }

    #[test]
    fn invalid_name_is_rejected() {
        assert!(World::generate("bad name", 1).is_err());
    }

    #[test]
    fn uses_only_known_tiles_and_both_layers() {
        let world = World::generate("BLOCKFOLK", 1).unwrap();
        for layer in [LAYER_FOREGROUND, LAYER_BACKGROUND] {
            for tile in world.tiles(layer) {
                assert!((*tile) <= TILE_BOUNDARY);
            }
        }
        assert!(world.tiles(LAYER_BACKGROUND).iter().any(|t| *t != TILE_AIR));
    }

    #[test]
    fn spawn_is_clear_and_protected() {
        let world = World::generate("BLOCKFOLK", 1).unwrap();
        assert_eq!(
            world.tile(LAYER_FOREGROUND, SPAWN_X, SPAWN_Y),
            Some(TILE_DIRT)
        );
        for y in MIN_SPAWN_Y..SPAWN_Y {
            for x in MIN_SPAWN_X..=MAX_SPAWN_X {
                assert_eq!(world.tile(LAYER_FOREGROUND, x, y), Some(TILE_AIR));
                assert!(is_protected(x, y));
            }
        }
        assert!(is_protected(0, 10));
        assert!(!is_protected(20, 20));
    }

    #[test]
    fn seed_is_retained_for_version() {
        let world = World::generate("BLOCKFOLK", 9).unwrap();
        assert_eq!(world.generation_id(), 9);
        assert_eq!(world.generator_version(), GENERATOR_VERSION);
        assert_eq!(
            world.seed(),
            &world_seed(world.name_hash(), 9, GENERATOR_VERSION)
        );
        let _ = format!("{:?}", world.name_hash());
    }
}
