use alloc::vec;
use alloc::vec::Vec;

use game_protocol::{
    LAYER_BACKGROUND, LAYER_FOREGROUND, TILE_AIR, TILE_BEDROCK, TILE_BOUNDARY, TILE_DIRT,
    TILE_DOOR, TILE_LAVA, TILE_ROCK, WORLD_HEIGHT, WORLD_WIDTH,
};

use game_protocol::is_crop_tile;

use crate::names::{NameError, WorldName, world_id, world_seed};

pub const GENERATOR_VERSION: u16 = 6;
pub const DIRT_PERCENT: u32 = 90;
pub const ROCK_PERCENT: u32 = 5;
pub const LAVA_PERCENT: u32 = 5;

const LAVA_ZONE_ROWS: i32 = 3;
const LAVA_ZONE_CHANCE_PERCENT: u64 = 35;
const ROCK_CHANCE_PERCENT: u64 = 5;
pub const SPAWN_X: u16 = 50;
pub const SPAWN_Y: u16 = 38;

const MIN_SPAWN_X: u16 = 46;
const MAX_SPAWN_X: u16 = 54;
const MIN_SPAWN_Y: u16 = 31;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlantedCrop {
    pub seed_item: u16,
    pub planted_at_tick: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    name_hash: [u8; 32],
    generation_id: u64,
    generator_version: u16,
    seed: [u8; 32],
    foreground: Vec<u16>,
    background: Vec<u16>,
    crops: Vec<Option<PlantedCrop>>,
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
            crops: vec![None; (WORLD_WIDTH * WORLD_HEIGHT) as usize],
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

    pub fn crop_at(&self, x: u16, y: u16) -> Option<PlantedCrop> {
        if x >= WORLD_WIDTH || y >= WORLD_HEIGHT {
            return None;
        }
        self.crops[index(x, y)]
    }

    pub fn crops(&self) -> &[Option<PlantedCrop>] {
        &self.crops
    }

    /// Record a crop. `tile` must already be the sprout tile at `planted_at_tick`.
    pub fn plant_crop(&mut self, x: u16, y: u16, crop: PlantedCrop) -> bool {
        if x >= WORLD_WIDTH || y >= WORLD_HEIGHT {
            return false;
        }
        let idx = index(x, y);
        self.crops[idx] = Some(crop);
        true
    }

    pub fn clear_crop(&mut self, x: u16, y: u16) {
        if x < WORLD_WIDTH && y < WORLD_HEIGHT {
            self.crops[index(x, y)] = None;
        }
    }

    pub fn clear_crops(&mut self) {
        self.crops.fill(None);
    }

    /// Deterministic growth: tile stage is `dirt_crop_tile(now - planted_at_tick)`.
    /// Returns the number of crop tiles that changed stage.
    pub fn advance_crops(&mut self, now_tick: u64) -> usize {
        self.advance_crops_with(now_tick, |_, _| {})
    }

    pub fn advance_crops_with(
        &mut self,
        now_tick: u64,
        mut on_change: impl FnMut(u16, u16),
    ) -> usize {
        let mut changed = 0;
        for idx in 0..self.crops.len() {
            let Some(crop) = self.crops[idx] else {
                continue;
            };
            let stage =
                crate::metadata::dirt_crop_tile(now_tick.saturating_sub(crop.planted_at_tick));
            if self.background[idx] == stage {
                continue;
            }
            self.background[idx] = stage;
            changed += 1;
            on_change(
                (idx % WORLD_WIDTH as usize) as u16,
                (idx / WORLD_WIDTH as usize) as u16,
            );
        }
        changed
    }

    /// Crop tile stage for tick `now_tick`, or None when no crop is recorded.
    pub fn crop_stage_at(&self, x: u16, y: u16, now_tick: u64) -> Option<u16> {
        self.crop_at(x, y).map(|crop| {
            crate::metadata::dirt_crop_tile(now_tick.saturating_sub(crop.planted_at_tick))
        })
    }

    fn set_unchecked(&mut self, layer: u8, x: u16, y: u16, tile: u16) {
        let idx = index(x, y);
        if layer == LAYER_BACKGROUND {
            self.background[idx] = tile;
        } else {
            self.foreground[idx] = tile;
        }
        if layer == LAYER_BACKGROUND && !is_crop_tile(tile) {
            self.crops[idx] = None;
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

pub(crate) fn tile_hash(seed: &[u8; 32], x: u16, y: u16, salt: u64) -> u64 {
    let words = seed
        .as_chunks::<8>()
        .0
        .iter()
        .fold(0u64, |acc, chunk| acc ^ u64::from_le_bytes(*chunk));
    let coord = (x as u64) | ((y as u64) << 16);
    mix64(words ^ coord.wrapping_mul(0x9e3779b97f4a7c15) ^ salt)
}

/// World boundary, the spawn door and the bedrock below it are indestructible.
pub fn is_protected(x: u16, y: u16) -> bool {
    x == 0
        || x == WORLD_WIDTH - 1
        || y == WORLD_HEIGHT - 1
        || (x == SPAWN_X && (y == SPAWN_Y - 1 || y == SPAWN_Y))
}

fn smooth_wave(x: i32, period: i32, amplitude: i32, phase: i32) -> i32 {
    let p = (x + phase).rem_euclid(period);
    let half = period / 2;
    let t = if p <= half { p } else { period - p };
    (2 * t - half) * amplitude / half
}

fn hill_wave(seed: &[u8; 32], x: u16) -> i32 {
    let phase1 = (tile_hash(seed, 0, 0, 4) % 53) as i32;
    let phase2 = (tile_hash(seed, 0, 0, 5) % 21) as i32;
    smooth_wave(i32::from(x), 53, 2, phase1) + smooth_wave(i32::from(x), 21, 1, phase2)
}

fn surface_height(seed: &[u8; 32], x: u16) -> i32 {
    if (MIN_SPAWN_X..=MAX_SPAWN_X).contains(&x) {
        return i32::from(SPAWN_Y);
    }
    let anchor = hill_wave(seed, SPAWN_X);
    (i32::from(SPAWN_Y) + hill_wave(seed, x) - anchor).clamp(34, 41)
}

fn generate_foreground(seed: &[u8; 32], x: u16, y: u16) -> u16 {
    if x == 0 || x == WORLD_WIDTH - 1 || y == WORLD_HEIGHT - 1 {
        return TILE_BOUNDARY;
    }
    if (MIN_SPAWN_X..=MAX_SPAWN_X).contains(&x) && y == SPAWN_Y {
        return if x == SPAWN_X {
            TILE_BEDROCK
        } else {
            TILE_DIRT
        };
    }
    if (MIN_SPAWN_X..=MAX_SPAWN_X).contains(&x) && (MIN_SPAWN_Y..SPAWN_Y).contains(&y) {
        return TILE_AIR;
    }
    let surface = surface_height(seed, x);
    let yi = i32::from(y);
    if yi < surface {
        return TILE_AIR;
    }
    if yi == surface {
        return TILE_DIRT;
    }
    if yi >= (WORLD_HEIGHT as i32 - 1 - LAVA_ZONE_ROWS)
        && tile_hash(seed, x, y, 9) % 100 < LAVA_ZONE_CHANCE_PERCENT
    {
        return TILE_LAVA;
    }
    if tile_hash(seed, x, y, 2) % 100 < ROCK_CHANCE_PERCENT {
        TILE_ROCK
    } else {
        TILE_DIRT
    }
}

fn generate_background(_seed: &[u8; 32], x: u16, y: u16, foreground: u16) -> u16 {
    if x == SPAWN_X && y == SPAWN_Y - 1 {
        return TILE_DOOR;
    }
    if foreground == TILE_AIR || foreground == TILE_BOUNDARY {
        TILE_AIR
    } else {
        foreground
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::{DIRT_CROP_GROW_TICKS, DIRT_CROP_SPROUT_TICKS};
    use alloc::format;
    use game_protocol::{TILE_CROP_GROWING, TILE_CROP_MATURE, TILE_CROP_SPROUT};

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
                assert!((*tile) <= TILE_BEDROCK);
            }
        }
        assert!(world.tiles(LAYER_BACKGROUND).iter().any(|t| *t != TILE_AIR));
    }

    #[test]
    fn spawn_door_and_bedrock_are_protected() {
        let world = World::generate("BLOCKFOLK", 1).unwrap();
        assert_eq!(
            world.tile(LAYER_FOREGROUND, SPAWN_X, SPAWN_Y - 1),
            Some(TILE_AIR)
        );
        assert_eq!(
            world.tile(LAYER_BACKGROUND, SPAWN_X, SPAWN_Y - 1),
            Some(TILE_DOOR)
        );
        assert_eq!(
            world.tile(LAYER_FOREGROUND, SPAWN_X, SPAWN_Y),
            Some(TILE_BEDROCK)
        );
        for y in MIN_SPAWN_Y..SPAWN_Y {
            for x in MIN_SPAWN_X..=MAX_SPAWN_X {
                assert_eq!(world.tile(LAYER_FOREGROUND, x, y), Some(TILE_AIR));
                if x == SPAWN_X && y == SPAWN_Y - 1 {
                    assert!(is_protected(x, y));
                } else {
                    assert!(!is_protected(x, y));
                }
            }
        }
        assert!(is_protected(0, 10));
        assert!(is_protected(SPAWN_X, SPAWN_Y));
        assert!(is_protected(SPAWN_X, SPAWN_Y - 1));
        assert!(!is_protected(SPAWN_X, SPAWN_Y + 1));
        assert!(!is_protected(MIN_SPAWN_X, SPAWN_Y));
        assert!(!is_protected(MAX_SPAWN_X, SPAWN_Y));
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

    #[test]
    fn surface_hills_are_gentle_and_spawn_is_flat() {
        let world = World::generate("BLOCKFOLK", 1).unwrap();
        let mut heights = alloc::vec::Vec::new();
        for x in 1..WORLD_WIDTH - 1 {
            let surface_y = (0..WORLD_HEIGHT - 1)
                .find(|y| world.tile(LAYER_FOREGROUND, x, *y) != Some(TILE_AIR))
                .expect("terrain surface");
            assert!(matches!(
                world.tile(LAYER_FOREGROUND, x, surface_y),
                Some(TILE_DIRT | TILE_BEDROCK)
            ));
            heights.push(surface_y);
        }
        let min = *heights.iter().min().unwrap();
        let max = *heights.iter().max().unwrap();
        assert!(max - min <= 7, "hills too extreme: {min}..{max}");
        for pair in heights.windows(2) {
            assert!(pair[0].abs_diff(pair[1]) <= 2, "surface step too steep");
        }
        for x in MIN_SPAWN_X..=MAX_SPAWN_X {
            let surface = (0..WORLD_HEIGHT - 1)
                .find(|y| world.tile(LAYER_FOREGROUND, x, *y) != Some(TILE_AIR))
                .unwrap();
            assert_eq!(surface, SPAWN_Y);
        }
    }

    #[test]
    fn rock_and_lava_are_scattered_procedurally() {
        let world = World::generate("BLOCKFOLK", 1).unwrap();
        let lava_start = WORLD_HEIGHT - 1 - LAVA_ZONE_ROWS as u16;
        let mut rock_above_lava_zone = 0usize;
        let mut lava_in_zone = 0usize;
        let mut rock_rows_with_rock = [false; 8];
        for x in 1..WORLD_WIDTH - 1 {
            let surface = (0..WORLD_HEIGHT - 1)
                .find(|y| world.tile(LAYER_FOREGROUND, x, *y) != Some(TILE_AIR))
                .unwrap();
            for y in surface..WORLD_HEIGHT - 1 {
                let tile = world.tile(LAYER_FOREGROUND, x, y).unwrap();
                if tile == TILE_ROCK {
                    if y < lava_start {
                        rock_above_lava_zone += 1;
                        let band = ((y - surface) as usize / 3).min(rock_rows_with_rock.len() - 1);
                        rock_rows_with_rock[band] = true;
                    }
                } else if tile == TILE_LAVA {
                    assert!(y >= lava_start, "lava outside bottom zone: x={x}, y={y}");
                    lava_in_zone += 1;
                }
            }
        }
        assert!(
            rock_above_lava_zone > 50,
            "rock should be scattered inside dirt"
        );
        assert!(
            rock_rows_with_rock.iter().filter(|seen| **seen).count() >= 2,
            "rock should span multiple depth bands, not one neat layer"
        );
        assert!(lava_in_zone > 20);
    }

    #[test]
    fn crop_growth_is_tick_based_and_reset_clears_crops() {
        let mut world = World::generate("BLOCKFOLK", 1).unwrap();
        world.set_tile(LAYER_BACKGROUND, 20, 19, TILE_CROP_SPROUT);
        assert!(world.plant_crop(
            20,
            19,
            PlantedCrop {
                seed_item: game_protocol::ITEM_DIRT_SEED,
                planted_at_tick: 10
            }
        ));
        assert_eq!(world.advance_crops(10 + DIRT_CROP_SPROUT_TICKS - 1), 0);
        assert_eq!(world.tile(LAYER_BACKGROUND, 20, 19), Some(TILE_CROP_SPROUT));
        assert_eq!(world.advance_crops(10 + DIRT_CROP_SPROUT_TICKS), 1);
        assert_eq!(
            world.tile(LAYER_BACKGROUND, 20, 19),
            Some(TILE_CROP_GROWING)
        );
        assert_eq!(world.advance_crops(10 + DIRT_CROP_GROW_TICKS), 1);
        assert_eq!(world.tile(LAYER_BACKGROUND, 20, 19), Some(TILE_CROP_MATURE));
        assert_eq!(world.advance_crops(u64::MAX), 0);
        world.clear_crops();
        assert!(world.crop_at(20, 19).is_none());
    }

    #[test]
    fn setting_non_crop_tile_clears_crop_record() {
        let mut world = World::generate("BLOCKFOLK", 1).unwrap();
        world.set_tile(LAYER_BACKGROUND, 20, 19, TILE_CROP_SPROUT);
        world.plant_crop(
            20,
            19,
            PlantedCrop {
                seed_item: game_protocol::ITEM_DIRT_SEED,
                planted_at_tick: 0,
            },
        );
        world.set_tile(LAYER_BACKGROUND, 20, 19, TILE_AIR);
        assert!(world.crop_at(20, 19).is_none());
    }

    #[test]
    fn underground_mix_is_about_90_dirt_5_rock_5_lava() {
        let world = World::generate("BLOCKFOLK", 1).unwrap();
        let mut dirt = 0usize;
        let mut rock = 0usize;
        let mut lava = 0usize;
        for x in 1..WORLD_WIDTH - 1 {
            let mut surface = 0u16;
            for y in 0..WORLD_HEIGHT - 1 {
                if world.tile(LAYER_FOREGROUND, x, y) != Some(TILE_AIR) {
                    surface = y;
                    break;
                }
            }
            for y in surface..WORLD_HEIGHT - 1 {
                match world.tile(LAYER_FOREGROUND, x, y).unwrap() {
                    TILE_DIRT => dirt += 1,
                    TILE_ROCK => rock += 1,
                    TILE_BEDROCK => {
                        assert_eq!((x, y), (SPAWN_X, SPAWN_Y));
                    }
                    TILE_LAVA => {
                        lava += 1;
                        assert!(
                            y >= WORLD_HEIGHT - 1 - LAVA_ZONE_ROWS as u16,
                            "lava not at bottom: x={x}, y={y}"
                        );
                    }
                    other => panic!("unexpected tile {other}"),
                }
            }
        }
        let total = dirt + rock + lava;
        let dirt_pct = dirt * 100 / total;
        let rock_pct = rock * 100 / total;
        let lava_pct = lava * 100 / total;
        assert!((85..=94).contains(&dirt_pct), "dirt {dirt_pct}%");
        assert!((2..=8).contains(&rock_pct), "rock {rock_pct}%");
        assert!((3..=8).contains(&lava_pct), "lava {lava_pct}%");
        assert_eq!(DIRT_PERCENT + ROCK_PERCENT + LAVA_PERCENT, 100);
    }
}
