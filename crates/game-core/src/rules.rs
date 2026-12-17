use game_protocol::{
    ITEM_NONE, LAYER_BACKGROUND, LAYER_FOREGROUND, TILE_AIR, WORLD_HEIGHT, WORLD_WIDTH,
    tile_for_item,
};

use crate::metadata::block_metadata;
use crate::{Inventory, InventoryError, PlayerState, World, is_protected};

pub const ACTION_COOLDOWN_TICKS: u32 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionError {
    OutOfBounds,
    InvalidLayer,
    Protected,
    Empty,
    UnsupportedTile,
    OutOfReach,
    Cooldown,
    NoItem,
    Collision,
    Inventory(InventoryError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BreakDrop {
    pub item: u16,
    pub quantity: u16,
    pub seed_item: Option<u16>,
    pub seed_quantity: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitResult {
    Progress { hits: u16, hits_needed: u16 },
    Broken(BreakDrop),
}

pub fn tick_action_cooldown(cooldown: &mut u32) {
    *cooldown = cooldown.saturating_sub(1);
}

fn in_reach(player: &PlayerState, x: u16, y: u16) -> bool {
    player.reach_bounds(&crate::PLAYER_METADATA).contains(x, y)
}

fn overlaps_player(player: &PlayerState, x: u16, y: u16) -> bool {
    let min_x = player.x.div_euclid(crate::FIXED_ONE);
    let max_x = (player.x + crate::PLAYER_WIDTH - 1).div_euclid(crate::FIXED_ONE);
    let min_y = player.y.div_euclid(crate::FIXED_ONE);
    let max_y = (player.y + crate::PLAYER_HEIGHT - 1).div_euclid(crate::FIXED_ONE);
    let tx = i32::from(x);
    let ty = i32::from(y);
    tx >= min_x && tx <= max_x && ty >= min_y && ty <= max_y
}

fn validate_target(
    player: &PlayerState,
    x: u16,
    y: u16,
    layer: u8,
    cooldown: u32,
) -> Result<(), ActionError> {
    if x >= WORLD_WIDTH || y >= WORLD_HEIGHT {
        return Err(ActionError::OutOfBounds);
    }
    if layer != LAYER_FOREGROUND && layer != LAYER_BACKGROUND {
        return Err(ActionError::InvalidLayer);
    }
    if cooldown > 0 {
        return Err(ActionError::Cooldown);
    }
    if is_protected(x, y) {
        return Err(ActionError::Protected);
    }
    if !in_reach(player, x, y) {
        return Err(ActionError::OutOfReach);
    }
    Ok(())
}

pub fn seed_drop_roll(world: &World, x: u16, y: u16, tile: u16, nonce: u64) -> u8 {
    let salt = 0xd1b5_4a32_d192_ed03u64 ^ nonce.rotate_left(17) ^ (u64::from(tile) << 32);
    (crate::world::tile_hash(world.seed(), x, y, salt) % 100) as u8
}

pub fn hit_block(
    world: &mut World,
    player: &PlayerState,
    layer: u8,
    x: u16,
    y: u16,
    cooldown: &mut u32,
    hits: &mut u16,
    nonce: u64,
) -> Result<HitResult, ActionError> {
    validate_target(player, x, y, layer, *cooldown)?;
    let tile = world.tile(layer, x, y).ok_or(ActionError::OutOfBounds)?;
    if tile == TILE_AIR {
        return Err(ActionError::Empty);
    }
    let meta = block_metadata(tile).ok_or(ActionError::UnsupportedTile)?;
    let hits_needed = meta.hits_to_break.max(1);
    *hits = hits.saturating_add(1);
    *cooldown = ACTION_COOLDOWN_TICKS;
    if *hits < hits_needed {
        return Ok(HitResult::Progress {
            hits: *hits,
            hits_needed,
        });
    }
    let seed_item = if meta.is_farmable()
        && seed_drop_roll(world, x, y, tile, nonce) < meta.seed_drop_chance_percent
    {
        meta.seed.map(|seed| seed.item)
    } else {
        None
    };
    world.set_tile(layer, x, y, TILE_AIR);
    *hits = 0;
    Ok(HitResult::Broken(BreakDrop {
        item: meta.drop_item,
        quantity: 1,
        seed_item,
        seed_quantity: u16::from(seed_item.is_some()),
    }))
}

pub fn place_block(
    world: &mut World,
    inventory: &mut Inventory,
    player: &PlayerState,
    layer: u8,
    x: u16,
    y: u16,
    cooldown: &mut u32,
) -> Result<u16, ActionError> {
    validate_target(player, x, y, layer, *cooldown)?;
    let stack = inventory.selected_stack();
    if stack.item == ITEM_NONE || stack.quantity == 0 {
        return Err(ActionError::NoItem);
    }
    let tile = tile_for_item(stack.item).ok_or(ActionError::NoItem)?;
    let current = world.tile(layer, x, y).ok_or(ActionError::OutOfBounds)?;
    if current != TILE_AIR {
        return Err(ActionError::Empty);
    }
    if layer == LAYER_FOREGROUND && overlaps_player(player, x, y) {
        return Err(ActionError::Collision);
    }
    inventory
        .consume_selected(1)
        .map_err(ActionError::Inventory)?;
    world.set_tile(layer, x, y, tile);
    *cooldown = ACTION_COOLDOWN_TICKS;
    Ok(tile)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::{DIRT_SEED_DROP_CHANCE_PERCENT, DIRT_SEED_METADATA, block_metadata};
    use game_protocol::{ITEM_DIRT, ITEM_DIRT_SEED, ITEM_ROCK, TILE_DIRT, TILE_ROCK};

    fn test_world_and_player() -> (World, PlayerState, Inventory) {
        let mut world = World::generate("BLOCKFOLK", 1).unwrap();
        for layer in [LAYER_FOREGROUND, LAYER_BACKGROUND] {
            for y in 0..WORLD_HEIGHT {
                for x in 0..WORLD_WIDTH {
                    world.set_tile(layer, x, y, TILE_AIR);
                }
            }
        }
        let player = PlayerState {
            x: 20 * crate::FIXED_ONE,
            y: 18 * crate::FIXED_ONE,
            vx: 0,
            vy: 0,
            grounded: false,
        };
        (world, player, Inventory::new())
    }

    fn break_once(
        world: &mut World,
        player: &PlayerState,
        layer: u8,
        x: u16,
        y: u16,
        nonce: u64,
    ) -> Result<BreakDrop, ActionError> {
        let mut hits = 0;
        loop {
            let mut cooldown = 0;
            match hit_block(world, player, layer, x, y, &mut cooldown, &mut hits, nonce)? {
                HitResult::Progress { .. } => continue,
                HitResult::Broken(drop) => return Ok(drop),
            }
        }
    }

    #[test]
    fn dirt_takes_three_hits_drops_on_ground_and_place_consumes_once() {
        let (mut world, player, mut inventory) = test_world_and_player();
        world.set_tile(LAYER_FOREGROUND, 22, 20, TILE_DIRT);
        let mut cooldown = 0;
        let mut hits = 0;
        let nonce = 0;
        assert_eq!(
            hit_block(
                &mut world,
                &player,
                LAYER_FOREGROUND,
                22,
                20,
                &mut cooldown,
                &mut hits,
                nonce
            ),
            Ok(HitResult::Progress {
                hits: 1,
                hits_needed: 3
            })
        );
        assert_eq!(
            hit_block(
                &mut world,
                &player,
                LAYER_FOREGROUND,
                22,
                20,
                &mut cooldown,
                &mut hits,
                nonce
            ),
            Err(ActionError::Cooldown)
        );
        cooldown = 0;
        assert_eq!(
            hit_block(
                &mut world,
                &player,
                LAYER_FOREGROUND,
                22,
                20,
                &mut cooldown,
                &mut hits,
                nonce
            ),
            Ok(HitResult::Progress {
                hits: 2,
                hits_needed: 3
            })
        );
        cooldown = 0;
        let roll = seed_drop_roll(&world, 22, 20, TILE_DIRT, nonce);
        let broken = hit_block(
            &mut world,
            &player,
            LAYER_FOREGROUND,
            22,
            20,
            &mut cooldown,
            &mut hits,
            nonce,
        )
        .unwrap();
        let HitResult::Broken(drop) = broken else {
            panic!("third hit must break dirt");
        };
        assert_eq!(drop.item, ITEM_DIRT);
        assert_eq!(drop.quantity, 1);
        assert_eq!(
            drop.seed_item,
            (roll < DIRT_SEED_DROP_CHANCE_PERCENT).then_some(ITEM_DIRT_SEED)
        );
        assert_eq!(world.tile(LAYER_FOREGROUND, 22, 20), Some(TILE_AIR));
        assert_eq!(inventory.slots()[0].quantity, 0);

        inventory.add(ITEM_DIRT, 1).unwrap();
        cooldown = 0;
        assert_eq!(
            place_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_FOREGROUND,
                22,
                20,
                &mut cooldown
            ),
            Ok(TILE_DIRT)
        );
        assert_eq!(world.tile(LAYER_FOREGROUND, 22, 20), Some(TILE_DIRT));
        assert_eq!(inventory.slots()[0].quantity, 0);
    }

    #[test]
    fn invalid_reach_protected_layer_cooldown_and_collision_fail_unchanged() {
        let (mut world, player, mut inventory) = test_world_and_player();
        world.set_tile(LAYER_FOREGROUND, 20, 20, TILE_ROCK);
        world.set_tile(LAYER_FOREGROUND, 0, 10, TILE_ROCK);
        world.set_tile(LAYER_FOREGROUND, 50, 38, TILE_DIRT);
        let mut cooldown = 0;
        let mut hits = 0;
        assert_eq!(
            hit_block(
                &mut world,
                &player,
                LAYER_FOREGROUND,
                40,
                20,
                &mut cooldown,
                &mut hits,
                0
            ),
            Err(ActionError::OutOfReach)
        );
        assert_eq!(
            hit_block(
                &mut world,
                &player,
                LAYER_FOREGROUND,
                0,
                10,
                &mut cooldown,
                &mut hits,
                0
            ),
            Err(ActionError::Protected)
        );
        assert_eq!(
            hit_block(&mut world, &player, 9, 20, 20, &mut cooldown, &mut hits, 0),
            Err(ActionError::InvalidLayer)
        );
        assert_eq!(world.tile(LAYER_FOREGROUND, 20, 20), Some(TILE_ROCK));
        assert_eq!(inventory.slots()[0].quantity, 0);

        cooldown = 1;
        assert_eq!(
            hit_block(
                &mut world,
                &player,
                LAYER_FOREGROUND,
                20,
                20,
                &mut cooldown,
                &mut hits,
                0
            ),
            Err(ActionError::Cooldown)
        );
        cooldown = 0;

        let mut with_dirt = Inventory::new();
        with_dirt.add(ITEM_DIRT, 1).unwrap();
        assert_eq!(
            place_block(
                &mut world,
                &mut with_dirt,
                &player,
                LAYER_FOREGROUND,
                20,
                18,
                &mut cooldown
            ),
            Err(ActionError::Collision)
        );
        assert_eq!(with_dirt.slots()[0].quantity, 1);
    }

    #[test]
    fn blocked_break_with_full_inventory_still_drops() {
        let (mut world, player, mut inventory) = test_world_and_player();
        world.set_tile(LAYER_FOREGROUND, 20, 20, TILE_ROCK);
        for _ in 0..game_protocol::INVENTORY_SLOTS {
            inventory.add(ITEM_DIRT, 99).unwrap();
        }
        let before = inventory.clone();
        assert_eq!(
            break_once(&mut world, &player, LAYER_FOREGROUND, 20, 20, 7),
            Ok(BreakDrop {
                item: ITEM_ROCK,
                quantity: 1,
                seed_item: None,
                seed_quantity: 0,
            })
        );
        assert_eq!(world.tile(LAYER_FOREGROUND, 20, 20), Some(TILE_AIR));
        assert_eq!(inventory, before);
    }

    #[test]
    fn background_layer_can_be_edited_without_player_collision() {
        let (mut world, player, mut inventory) = test_world_and_player();
        world.set_tile(LAYER_BACKGROUND, 20, 18, TILE_ROCK);
        assert_eq!(
            break_once(&mut world, &player, LAYER_BACKGROUND, 20, 18, 3),
            Ok(BreakDrop {
                item: ITEM_ROCK,
                quantity: 1,
                seed_item: None,
                seed_quantity: 0,
            })
        );
        inventory.add(ITEM_ROCK, 1).unwrap();
        let mut cooldown = 0;
        assert_eq!(
            place_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_BACKGROUND,
                20,
                18,
                &mut cooldown
            ),
            Ok(TILE_ROCK)
        );
        assert_eq!(world.tile(LAYER_BACKGROUND, 20, 18), Some(TILE_ROCK));
    }

    #[test]
    fn reach_uses_player_metadata_bounds() {
        let (mut world, player, _) = test_world_and_player();
        for (x, y) in [(18, 16), (22, 20), (20, 16), (20, 20), (18, 18), (22, 18)] {
            world.set_tile(LAYER_FOREGROUND, x, y, TILE_DIRT);
        }
        for (x, y) in [(18, 16), (22, 20), (20, 16), (20, 20), (18, 18), (22, 18)] {
            assert_eq!(
                break_once(&mut world, &player, LAYER_FOREGROUND, x, y, 1),
                Ok(BreakDrop {
                    item: ITEM_DIRT,
                    quantity: 1,
                    seed_item: (seed_drop_roll(&world, x, y, TILE_DIRT, 1)
                        < DIRT_SEED_DROP_CHANCE_PERCENT)
                        .then_some(ITEM_DIRT_SEED),
                    seed_quantity: u16::from(
                        seed_drop_roll(&world, x, y, TILE_DIRT, 1) < DIRT_SEED_DROP_CHANCE_PERCENT
                    ),
                })
            );
        }
        let mut cooldown = 0;
        let mut hits = 0;
        assert_eq!(
            hit_block(
                &mut world,
                &player,
                LAYER_FOREGROUND,
                23,
                18,
                &mut cooldown,
                &mut hits,
                1
            ),
            Err(ActionError::OutOfReach)
        );
        assert_eq!(
            hit_block(
                &mut world,
                &player,
                LAYER_FOREGROUND,
                20,
                21,
                &mut cooldown,
                &mut hits,
                1
            ),
            Err(ActionError::OutOfReach)
        );
    }

    #[test]
    fn spawn_floor_below_player_is_breakable() {
        let mut world = World::generate("BLOCKFOLK", 1).unwrap();
        let player = PlayerState::spawn();
        let hit = break_once(
            &mut world,
            &player,
            LAYER_FOREGROUND,
            crate::SPAWN_X,
            crate::SPAWN_Y,
            0,
        )
        .unwrap();
        assert_eq!(hit.item, ITEM_DIRT);
    }

    #[test]
    fn dirt_seed_growth_and_drop_chance_are_metadata_driven() {
        let dirt = block_metadata(TILE_DIRT).unwrap();
        assert!(dirt.is_farmable());
        assert_eq!(DIRT_SEED_METADATA.grow_time_seconds, 31);
        let world = World::generate("BLOCKFOLK", 1).unwrap();
        let seeds = (0..1000u64)
            .filter(|nonce| {
                seed_drop_roll(&world, 20, 20, TILE_DIRT, *nonce) < dirt.seed_drop_chance_percent
            })
            .count();
        assert!(
            (70..=130).contains(&seeds),
            "unexpected seed rate: {seeds}/1000"
        );
    }
}
