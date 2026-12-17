use game_protocol::{
    ITEM_NONE, LAYER_BACKGROUND, LAYER_FOREGROUND, TILE_AIR, WORLD_HEIGHT, WORLD_WIDTH,
    item_for_tile, tile_for_item,
};

use crate::{Inventory, InventoryError, PLAYER_METADATA, PlayerState, World, is_protected};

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

pub fn tick_action_cooldown(cooldown: &mut u32) {
    *cooldown = cooldown.saturating_sub(1);
}

fn in_reach(player: &PlayerState, x: u16, y: u16) -> bool {
    player.reach_bounds(&PLAYER_METADATA).contains(x, y)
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

pub fn break_block(
    world: &mut World,
    inventory: &mut Inventory,
    player: &PlayerState,
    layer: u8,
    x: u16,
    y: u16,
    cooldown: &mut u32,
) -> Result<u16, ActionError> {
    validate_target(player, x, y, layer, *cooldown)?;
    let tile = world.tile(layer, x, y).ok_or(ActionError::OutOfBounds)?;
    if tile == TILE_AIR {
        return Err(ActionError::Empty);
    }
    let item = item_for_tile(tile).ok_or(ActionError::UnsupportedTile)?;
    let mut next_inventory = inventory.clone();
    next_inventory
        .add(item, 1)
        .map_err(ActionError::Inventory)?;
    world.set_tile(layer, x, y, TILE_AIR);
    *inventory = next_inventory;
    *cooldown = ACTION_COOLDOWN_TICKS;
    Ok(item)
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
    use game_protocol::{ITEM_DIRT, ITEM_ROCK, TILE_DIRT, TILE_ROCK};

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

    #[test]
    fn break_credits_once_and_place_consumes_once() {
        let (mut world, player, mut inventory) = test_world_and_player();
        world.set_tile(LAYER_FOREGROUND, 22, 20, TILE_DIRT);
        let mut cooldown = 0;
        assert_eq!(
            break_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_FOREGROUND,
                22,
                20,
                &mut cooldown
            ),
            Ok(ITEM_DIRT)
        );
        assert_eq!(world.tile(LAYER_FOREGROUND, 22, 20), Some(TILE_AIR));
        assert_eq!(inventory.slots()[0].quantity, 1);
        assert_eq!(
            break_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_FOREGROUND,
                22,
                20,
                &mut cooldown
            ),
            Err(ActionError::Cooldown)
        );
        cooldown = 0;
        assert_eq!(
            break_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_FOREGROUND,
                22,
                20,
                &mut cooldown
            ),
            Err(ActionError::Empty)
        );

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
        let inventory_before = inventory.clone();
        assert_eq!(
            break_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_FOREGROUND,
                40,
                20,
                &mut cooldown
            ),
            Err(ActionError::OutOfReach)
        );
        assert_eq!(
            break_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_FOREGROUND,
                0,
                10,
                &mut cooldown
            ),
            Err(ActionError::Protected)
        );
        assert_eq!(
            break_block(
                &mut world,
                &mut inventory,
                &player,
                9,
                20,
                20,
                &mut cooldown
            ),
            Err(ActionError::InvalidLayer)
        );
        assert_eq!(world.tile(LAYER_FOREGROUND, 20, 20), Some(TILE_ROCK));
        assert_eq!(inventory, inventory_before);

        cooldown = 1;
        assert_eq!(
            break_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_FOREGROUND,
                20,
                20,
                &mut cooldown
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
    fn failed_break_with_full_inventory_leaves_world_intact() {
        let (mut world, player, mut inventory) = test_world_and_player();
        world.set_tile(LAYER_FOREGROUND, 20, 20, TILE_ROCK);
        for _ in 0..game_protocol::INVENTORY_SLOTS {
            inventory.add(ITEM_DIRT, 99).unwrap();
        }
        let before = inventory.clone();
        let mut cooldown = 0;
        assert_eq!(
            break_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_FOREGROUND,
                20,
                20,
                &mut cooldown
            ),
            Err(ActionError::Inventory(InventoryError::Full))
        );
        assert_eq!(world.tile(LAYER_FOREGROUND, 20, 20), Some(TILE_ROCK));
        assert_eq!(inventory, before);
    }

    #[test]
    fn spawn_floor_below_player_is_breakable() {
        let mut world = World::generate("BLOCKFOLK", 1).unwrap();
        let player = PlayerState::spawn();
        let mut inventory = Inventory::new();
        let mut cooldown = 0;
        assert_eq!(
            break_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_FOREGROUND,
                crate::SPAWN_X,
                crate::SPAWN_Y,
                &mut cooldown,
            ),
            Ok(ITEM_DIRT)
        );
    }

    #[test]
    fn reach_uses_player_metadata_bounds() {
        let (mut world, player, mut inventory) = test_world_and_player();
        for (x, y) in [(18, 16), (22, 20), (20, 16), (20, 20), (18, 18), (22, 18)] {
            world.set_tile(LAYER_FOREGROUND, x, y, TILE_ROCK);
        }
        let mut cooldown = 0;
        for (x, y) in [(18, 16), (22, 20), (20, 16), (20, 20), (18, 18), (22, 18)] {
            cooldown = 0;
            assert_eq!(
                break_block(
                    &mut world,
                    &mut inventory,
                    &player,
                    LAYER_FOREGROUND,
                    x,
                    y,
                    &mut cooldown,
                ),
                Ok(ITEM_ROCK)
            );
        }
        cooldown = 0;
        assert_eq!(
            break_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_FOREGROUND,
                23,
                18,
                &mut cooldown,
            ),
            Err(ActionError::OutOfReach)
        );
        assert_eq!(
            break_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_FOREGROUND,
                20,
                21,
                &mut cooldown,
            ),
            Err(ActionError::OutOfReach)
        );
    }

    #[test]
    fn background_layer_can_be_edited_without_player_collision() {
        let (mut world, player, mut inventory) = test_world_and_player();
        world.set_tile(LAYER_BACKGROUND, 20, 18, TILE_ROCK);
        let mut cooldown = 0;
        assert_eq!(
            break_block(
                &mut world,
                &mut inventory,
                &player,
                LAYER_BACKGROUND,
                20,
                18,
                &mut cooldown
            ),
            Ok(ITEM_ROCK)
        );
        cooldown = 0;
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
}
