use game_protocol::{
    ITEM_DIRT, ITEM_DIRT_SEED, ITEM_LAVA, ITEM_ROCK, TILE_CROP_GROWING, TILE_CROP_MATURE,
    TILE_CROP_SPROUT, TILE_DIRT, TILE_LAVA, TILE_ROCK,
};

/// Prototype seed drop probability. Growtopia Wiki documents Dirt's 31s growth,
/// rarity, hardness and restore time, but not a seed drop chance.
pub const DIRT_SEED_DROP_CHANCE_PERCENT: u8 = 10;

/// Fixed simulation rate shared by client ticks and farming growth.
pub const SIMULATION_HZ: u64 = 64;
/// Mature crop and immature crop both break in one hit.
pub const CROP_HITS_TO_BREAK: u16 = 1;
/// Sprout lasts the first third of Dirt's 31s grow time.
pub const DIRT_CROP_SPROUT_TICKS: u64 =
    DIRT_SEED_METADATA.grow_time_seconds as u64 * SIMULATION_HZ / 3;
/// Total ticks from planting to mature stage (31s * 64 Hz = 1984 ticks).
pub const DIRT_CROP_GROW_TICKS: u64 = DIRT_SEED_METADATA.grow_time_seconds as u64 * SIMULATION_HZ;
/// Harvest yields for Dirt crops. Immature harvest returns the seed only.
pub const DIRT_CROP_HARVEST_BLOCK_ITEM: u16 = ITEM_DIRT;
pub const DIRT_CROP_HARVEST_BLOCK_QTY: u16 = 1;
pub const DIRT_CROP_HARVEST_SEED_ITEM: u16 = ITEM_DIRT_SEED;
pub const DIRT_CROP_HARVEST_SEED_QTY: u16 = 1;

/// Dirt crop tile for elapsed ticks since planting.
/// `elapsed < SPROUT_TICKS` sprout, `< GROW_TICKS` growing, otherwise mature.
pub fn dirt_crop_tile(elapsed_ticks: u64) -> u16 {
    if elapsed_ticks < DIRT_CROP_SPROUT_TICKS {
        TILE_CROP_SPROUT
    } else if elapsed_ticks < DIRT_CROP_GROW_TICKS {
        TILE_CROP_GROWING
    } else {
        TILE_CROP_MATURE
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeedMetadata {
    pub item: u16,
    pub name: &'static str,
    pub grow_time_seconds: u32,
    pub rarity: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockMetadata {
    pub tile: u16,
    pub name: &'static str,
    pub drop_item: u16,
    pub seed: Option<SeedMetadata>,
    pub hits_to_break: u16,
    pub restore_inactive_seconds: u32,
    pub rarity: u8,
    pub seed_drop_chance_percent: u8,
}

impl BlockMetadata {
    pub fn is_farmable(&self) -> bool {
        matches!(self.seed, Some(seed) if seed.grow_time_seconds > 0)
    }
}

pub const DIRT_SEED_METADATA: SeedMetadata = SeedMetadata {
    item: ITEM_DIRT_SEED,
    name: "Dirt Seed",
    grow_time_seconds: 31,
    rarity: 1,
};

pub const DIRT_BLOCK: BlockMetadata = BlockMetadata {
    tile: TILE_DIRT,
    name: "Dirt",
    drop_item: ITEM_DIRT,
    seed: Some(DIRT_SEED_METADATA),
    hits_to_break: 3,
    restore_inactive_seconds: 8,
    rarity: 1,
    seed_drop_chance_percent: DIRT_SEED_DROP_CHANCE_PERCENT,
};

pub const ROCK_BLOCK: BlockMetadata = BlockMetadata {
    tile: TILE_ROCK,
    name: "Rock",
    drop_item: ITEM_ROCK,
    seed: None,
    hits_to_break: 4,
    restore_inactive_seconds: 8,
    rarity: 1,
    seed_drop_chance_percent: 0,
};

pub const LAVA_BLOCK: BlockMetadata = BlockMetadata {
    tile: TILE_LAVA,
    name: "Lava",
    drop_item: ITEM_LAVA,
    seed: None,
    hits_to_break: 3,
    restore_inactive_seconds: 8,
    rarity: 1,
    seed_drop_chance_percent: 0,
};

const BLOCKS: [&BlockMetadata; 3] = [&DIRT_BLOCK, &ROCK_BLOCK, &LAVA_BLOCK];
const SEEDS: [&SeedMetadata; 1] = [&DIRT_SEED_METADATA];

pub fn block_metadata(tile: u16) -> Option<&'static BlockMetadata> {
    BLOCKS.iter().copied().find(|meta| meta.tile == tile)
}

pub fn seed_metadata(item: u16) -> Option<&'static SeedMetadata> {
    SEEDS.iter().copied().find(|meta| meta.item == item)
}

pub fn is_farmable_tile(tile: u16) -> bool {
    block_metadata(tile).is_some_and(BlockMetadata::is_farmable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirt_metadata_matches_growtopia_reference() {
        let dirt = block_metadata(TILE_DIRT).unwrap();
        assert_eq!(dirt.name, "Dirt");
        assert_eq!(dirt.hits_to_break, 3);
        assert_eq!(dirt.restore_inactive_seconds, 8);
        assert_eq!(dirt.rarity, 1);
        assert_eq!(dirt.seed_drop_chance_percent, 10);
        assert!(dirt.is_farmable());
        assert!(is_farmable_tile(TILE_DIRT));
        let seed = seed_metadata(ITEM_DIRT_SEED).unwrap();
        assert_eq!(seed.name, "Dirt Seed");
        assert_eq!(seed.grow_time_seconds, 31);
        assert_eq!(dirt.seed.unwrap().item, ITEM_DIRT_SEED);
    }

    #[test]
    fn rock_and_lava_are_not_farmable() {
        for tile in [TILE_ROCK, TILE_LAVA] {
            let meta = block_metadata(tile).unwrap();
            assert!(meta.hits_to_break >= 1);
            assert!(!meta.is_farmable());
            assert!(!is_farmable_tile(tile));
            assert_eq!(meta.seed_drop_chance_percent, 0);
        }
        assert!(block_metadata(0).is_none());
        assert!(seed_metadata(ITEM_DIRT).is_none());
    }

    #[test]
    fn dirt_crop_growth_boundaries_match_31_seconds_at_64_hz() {
        assert_eq!(DIRT_CROP_GROW_TICKS, 1984);
        assert_eq!(DIRT_CROP_SPROUT_TICKS, 661);
        assert_eq!(dirt_crop_tile(0), TILE_CROP_SPROUT);
        assert_eq!(dirt_crop_tile(DIRT_CROP_SPROUT_TICKS - 1), TILE_CROP_SPROUT);
        assert_eq!(dirt_crop_tile(DIRT_CROP_SPROUT_TICKS), TILE_CROP_GROWING);
        assert_eq!(dirt_crop_tile(DIRT_CROP_GROW_TICKS - 1), TILE_CROP_GROWING);
        assert_eq!(dirt_crop_tile(DIRT_CROP_GROW_TICKS), TILE_CROP_MATURE);
        assert_eq!(dirt_crop_tile(u64::MAX), TILE_CROP_MATURE);
    }

    #[test]
    fn dirt_crop_harvest_constants_are_explicit() {
        assert_eq!(CROP_HITS_TO_BREAK, 1);
        assert_eq!(DIRT_CROP_HARVEST_BLOCK_ITEM, ITEM_DIRT);
        assert_eq!(DIRT_CROP_HARVEST_BLOCK_QTY, 1);
        assert_eq!(DIRT_CROP_HARVEST_SEED_ITEM, ITEM_DIRT_SEED);
        assert_eq!(DIRT_CROP_HARVEST_SEED_QTY, 1);
        assert_eq!(DIRT_CROP_HARVEST_BLOCK_ITEM, DIRT_BLOCK.drop_item);
        assert_eq!(DIRT_CROP_HARVEST_SEED_ITEM, DIRT_SEED_METADATA.item);
    }
}
