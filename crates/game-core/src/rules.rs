use game_protocol::{
    ITEM_NONE, LAYER_BACKGROUND, LAYER_FOREGROUND, TILE_AIR, TILE_CROP_MATURE, TILE_CROP_SPROUT,
    TILE_DIRT, WORLD_HEIGHT, WORLD_WIDTH, is_crop_tile, tile_for_item,
};

use crate::metadata::{
    CROP_HITS_TO_BREAK, DIRT_CROP_HARVEST_BLOCK_ITEM, DIRT_CROP_HARVEST_BLOCK_QTY,
    DIRT_CROP_HARVEST_SEED_ITEM, DIRT_CROP_HARVEST_SEED_QTY, block_metadata, seed_metadata,
};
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
    /// Planting requires the selected stack to be a plantable seed.
    NotSeed,
    /// Planting target must be an empty foreground tile.
    Occupied,
    /// Planting requires solid foreground Dirt directly below the target.
    NotGrounded,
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
    if is_crop_tile(tile) {
        let hits_needed = CROP_HITS_TO_BREAK.max(1);
        *hits = hits.saturating_add(1);
        *cooldown = ACTION_COOLDOWN_TICKS;
        if *hits < hits_needed {
            return Ok(HitResult::Progress {
                hits: *hits,
                hits_needed,
            });
        }
        world.set_tile(layer, x, y, TILE_AIR);
        *hits = 0;
        let drop = if tile == TILE_CROP_MATURE {
            BreakDrop {
                item: DIRT_CROP_HARVEST_BLOCK_ITEM,
                quantity: DIRT_CROP_HARVEST_BLOCK_QTY,
                seed_item: Some(DIRT_CROP_HARVEST_SEED_ITEM),
                seed_quantity: DIRT_CROP_HARVEST_SEED_QTY,
            }
        } else {
            BreakDrop {
                item: DIRT_CROP_HARVEST_SEED_ITEM,
                quantity: DIRT_CROP_HARVEST_SEED_QTY,
                seed_item: None,
                seed_quantity: 0,
            }
        };
        return Ok(HitResult::Broken(drop));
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

/// Plant one selected seed into an empty foreground tile grounded on Dirt.
///
/// Rejection rules (checked in this order, no world/inventory mutation on Err):
/// bounds -> layer -> cooldown -> protected -> reach -> empty slot -> seed item ->
/// target occupied -> Dirt below -> player collision.
pub fn plant_dirt_seed(
    world: &mut World,
    inventory: &mut Inventory,
    player: &PlayerState,
    layer: u8,
    x: u16,
    y: u16,
    cooldown: &mut u32,
) -> Result<u16, ActionError> {
    validate_target(player, x, y, layer, *cooldown)?;
    if layer != LAYER_BACKGROUND {
        return Err(ActionError::InvalidLayer);
    }
    let stack = inventory.selected_stack();
    if stack.item == ITEM_NONE || stack.quantity == 0 {
        return Err(ActionError::NoItem);
    }
    if !seed_metadata(stack.item).is_some_and(|seed| seed.grow_time_seconds > 0) {
        return Err(ActionError::NotSeed);
    }
    let current = world.tile(layer, x, y).ok_or(ActionError::OutOfBounds)?;
    if current != TILE_AIR || world.tile(LAYER_FOREGROUND, x, y) != Some(TILE_AIR) {
        return Err(ActionError::Occupied);
    }
    let Some(below_y) = y.checked_add(1) else {
        return Err(ActionError::NotGrounded);
    };
    if world.tile(LAYER_BACKGROUND, x, below_y) != Some(TILE_DIRT) {
        return Err(ActionError::NotGrounded);
    }
    inventory
        .consume_selected(1)
        .map_err(ActionError::Inventory)?;
    world.set_tile(LAYER_BACKGROUND, x, y, TILE_CROP_SPROUT);
    *cooldown = ACTION_COOLDOWN_TICKS;
    Ok(TILE_CROP_SPROUT)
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
    use game_protocol::{
        ITEM_DIRT, ITEM_DIRT_SEED, ITEM_ROCK, TILE_CROP_GROWING, TILE_CROP_MATURE,
        TILE_CROP_SPROUT, TILE_DIRT, TILE_ROCK,
    };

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
    fn spawn_platform_is_protected_but_air_above_is_buildable() {
        let mut world = World::generate("BLOCKFOLK", 1).unwrap();
        let player = PlayerState::spawn();
        let mut cooldown = 0;
        let mut hits = 0;
        assert_eq!(
            hit_block(
                &mut world,
                &player,
                LAYER_FOREGROUND,
                crate::SPAWN_X,
                crate::SPAWN_Y,
                &mut cooldown,
                &mut hits,
                0
            ),
            Err(ActionError::Protected)
        );
        assert_eq!(
            world.tile(LAYER_FOREGROUND, crate::SPAWN_X, crate::SPAWN_Y),
            Some(game_protocol::TILE_BEDROCK)
        );

        let mut inventory = Inventory::new();
        inventory.add(ITEM_DIRT, 1).unwrap();
        assert_eq!(
            place_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_FOREGROUND,
                crate::SPAWN_X + 1,
                crate::SPAWN_Y - 1,
                &mut cooldown
            ),
            Ok(TILE_DIRT)
        );
        assert_eq!(
            world.tile(LAYER_FOREGROUND, crate::SPAWN_X + 1, crate::SPAWN_Y - 1),
            Some(TILE_DIRT)
        );

        let mut inventory = Inventory::new();
        inventory.add(ITEM_DIRT_SEED, 1).unwrap();
        let mut cooldown = 0;
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut inventory,
                &player,
                LAYER_BACKGROUND,
                crate::SPAWN_X - 1,
                crate::SPAWN_Y - 1,
                &mut cooldown
            ),
            Ok(TILE_CROP_SPROUT)
        );
    }

    fn plant_fixture() -> (World, PlayerState, Inventory) {
        let (mut world, player, mut inventory) = test_world_and_player();
        world.set_tile(LAYER_BACKGROUND, 20, 20, TILE_DIRT);
        inventory.add(ITEM_DIRT_SEED, 2).unwrap();
        (world, player, inventory)
    }

    #[test]
    fn plant_rejects_invalid_targets_without_mutating_world_or_inventory() {
        let (mut world, player, mut inventory) = plant_fixture();
        let snapshot = |world: &World, inventory: &Inventory| (world.clone(), inventory.clone());
        let assert_unchanged =
            |world: &World, inventory: &Inventory, before: &(World, Inventory)| {
                assert_eq!(world, &before.0);
                assert_eq!(inventory, &before.1);
            };

        // Out of bounds.
        let before = snapshot(&world, &inventory);
        let mut cooldown = 0;
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut inventory,
                &player,
                LAYER_BACKGROUND,
                WORLD_WIDTH,
                20,
                &mut cooldown
            ),
            Err(ActionError::OutOfBounds)
        );
        assert_eq!(cooldown, 0);
        assert_unchanged(&world, &inventory, &before);

        // Foreground layer is not plantable; seeds live in the background.
        let before = snapshot(&world, &inventory);
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut inventory,
                &player,
                LAYER_FOREGROUND,
                20,
                19,
                &mut cooldown
            ),
            Err(ActionError::InvalidLayer)
        );
        assert_unchanged(&world, &inventory, &before);

        // Cooldown.
        let before = snapshot(&world, &inventory);
        cooldown = 1;
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut inventory,
                &player,
                LAYER_BACKGROUND,
                20,
                19,
                &mut cooldown
            ),
            Err(ActionError::Cooldown)
        );
        assert_unchanged(&world, &inventory, &before);
        cooldown = 0;

        // Protected.
        let before = snapshot(&world, &inventory);
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut inventory,
                &player,
                LAYER_BACKGROUND,
                0,
                10,
                &mut cooldown
            ),
            Err(ActionError::Protected)
        );
        assert_unchanged(&world, &inventory, &before);

        // Out of reach.
        let before = snapshot(&world, &inventory);
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut inventory,
                &player,
                LAYER_BACKGROUND,
                40,
                20,
                &mut cooldown
            ),
            Err(ActionError::OutOfReach)
        );
        assert_unchanged(&world, &inventory, &before);

        // No item selected.
        let mut empty = Inventory::new();
        let before_world = world.clone();
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut empty,
                &player,
                LAYER_BACKGROUND,
                20,
                19,
                &mut cooldown
            ),
            Err(ActionError::NoItem)
        );
        assert_eq!(world, before_world);
        assert_eq!(empty, Inventory::new());

        // Selected item is not a seed.
        let mut dirt = Inventory::new();
        dirt.add(ITEM_DIRT, 1).unwrap();
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut dirt,
                &player,
                LAYER_BACKGROUND,
                20,
                19,
                &mut cooldown
            ),
            Err(ActionError::NotSeed)
        );
        assert_eq!(world, before_world);
        assert_eq!(dirt.slots()[0].quantity, 1);

        // Occupied target.
        world.set_tile(LAYER_BACKGROUND, 20, 19, TILE_DIRT);
        let before = snapshot(&world, &inventory);
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut inventory,
                &player,
                LAYER_BACKGROUND,
                20,
                19,
                &mut cooldown
            ),
            Err(ActionError::Occupied)
        );
        assert_unchanged(&world, &inventory, &before);
        world.set_tile(LAYER_BACKGROUND, 20, 19, TILE_AIR);

        // No Dirt directly below.
        world.set_tile(LAYER_BACKGROUND, 20, 20, TILE_AIR);
        world.set_tile(LAYER_BACKGROUND, 21, 20, TILE_ROCK);
        let before = snapshot(&world, &inventory);
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut inventory,
                &player,
                LAYER_BACKGROUND,
                20,
                19,
                &mut cooldown
            ),
            Err(ActionError::NotGrounded)
        );
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut inventory,
                &player,
                LAYER_BACKGROUND,
                21,
                19,
                &mut cooldown
            ),
            Err(ActionError::NotGrounded)
        );
        assert_unchanged(&world, &inventory, &before);
        world.set_tile(LAYER_BACKGROUND, 20, 20, TILE_DIRT);

        // Background crops do not collide with the player standing in front.
        world.set_tile(LAYER_BACKGROUND, 20, 19, TILE_DIRT);
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut inventory,
                &player,
                LAYER_BACKGROUND,
                20,
                18,
                &mut cooldown
            ),
            Ok(TILE_CROP_SPROUT)
        );
        assert_eq!(world.tile(LAYER_BACKGROUND, 20, 18), Some(TILE_CROP_SPROUT));
        assert_eq!(world.tile(LAYER_FOREGROUND, 20, 18), Some(TILE_AIR));
    }

    #[test]
    fn plant_consumes_exactly_one_seed_and_spawns_sprout() {
        let (mut world, player, mut inventory) = plant_fixture();
        let mut cooldown = 0;
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut inventory,
                &player,
                LAYER_BACKGROUND,
                20,
                19,
                &mut cooldown
            ),
            Ok(TILE_CROP_SPROUT)
        );
        assert_eq!(world.tile(LAYER_BACKGROUND, 20, 19), Some(TILE_CROP_SPROUT));
        assert_eq!(inventory.slots()[0].quantity, 1);
        assert_eq!(cooldown, ACTION_COOLDOWN_TICKS);

        world.set_tile(LAYER_BACKGROUND, 21, 20, TILE_DIRT);
        cooldown = 0;
        assert_eq!(
            plant_dirt_seed(
                &mut world,
                &mut inventory,
                &player,
                LAYER_BACKGROUND,
                21,
                19,
                &mut cooldown
            ),
            Ok(TILE_CROP_SPROUT)
        );
        assert_eq!(inventory.slots()[0].quantity, 0);
        assert_eq!(inventory.slots()[0].item, ITEM_NONE);
    }

    #[test]
    fn crop_harvest_yields_conserve_seed_and_block() {
        let (mut world, player, _) = test_world_and_player();
        world.set_tile(LAYER_BACKGROUND, 20, 20, TILE_DIRT);
        for (tile, expected) in [
            (
                TILE_CROP_SPROUT,
                BreakDrop {
                    item: ITEM_DIRT_SEED,
                    quantity: 1,
                    seed_item: None,
                    seed_quantity: 0,
                },
            ),
            (
                TILE_CROP_GROWING,
                BreakDrop {
                    item: ITEM_DIRT_SEED,
                    quantity: 1,
                    seed_item: None,
                    seed_quantity: 0,
                },
            ),
            (
                TILE_CROP_MATURE,
                BreakDrop {
                    item: ITEM_DIRT,
                    quantity: 1,
                    seed_item: Some(ITEM_DIRT_SEED),
                    seed_quantity: 1,
                },
            ),
        ] {
            world.set_tile(LAYER_BACKGROUND, 20, 19, tile);
            let mut cooldown = 0;
            let mut hits = 0;
            assert_eq!(
                hit_block(
                    &mut world,
                    &player,
                    LAYER_BACKGROUND,
                    20,
                    19,
                    &mut cooldown,
                    &mut hits,
                    0
                ),
                Ok(HitResult::Broken(expected))
            );
            assert_eq!(world.tile(LAYER_BACKGROUND, 20, 19), Some(TILE_AIR));
            assert_eq!(world.tile(LAYER_BACKGROUND, 20, 20), Some(TILE_DIRT));
            assert_eq!(hits, 0);
            assert_eq!(cooldown, ACTION_COOLDOWN_TICKS);
            // Repeated harvest on the now-empty tile yields nothing.
            cooldown = 0;
            assert_eq!(
                hit_block(
                    &mut world,
                    &player,
                    LAYER_BACKGROUND,
                    20,
                    19,
                    &mut cooldown,
                    &mut hits,
                    0
                ),
                Err(ActionError::Empty)
            );
        }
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
