use bevy::prelude::*;
use game_core::{
    ActionError, HitResult, Inventory, NameError, PlantedCrop, PlayerState, World, block_metadata,
    hit_block, place_block, plant_dirt_seed, tick_action_cooldown,
};
use game_protocol::{LAYER_BACKGROUND, LAYER_FOREGROUND, WORLD_HEIGHT, WORLD_WIDTH};

use super::contracts::{TileQuery, WorldInfo};

const FIXED_UPDATE_HZ: u64 = 64;

#[derive(Resource)]
pub struct WorldState {
    world: World,
    info: WorldInfo,
    revision: u64,
    foreground_revision: Vec<u64>,
    background_revision: Vec<u64>,
    action_cooldown: u32,
    hits: Vec<u16>,
    last_hit_tick: Vec<u64>,
    tick: u64,
    break_nonce: u64,
    epoch: u64,
    damage_revision: u64,
    damaged: Vec<usize>,
}

impl WorldState {
    pub fn new(name: &str, generation_id: u64) -> Self {
        let world = World::generate(name, generation_id).expect("default world name is valid");
        let info = WorldInfo {
            name: name.trim().to_ascii_uppercase(),
            generation_id,
            generator_version: world.generator_version(),
        };
        let cells = (WORLD_WIDTH * WORLD_HEIGHT) as usize;
        Self {
            world,
            info,
            revision: 1,
            foreground_revision: vec![1; cells],
            background_revision: vec![1; cells],
            action_cooldown: 0,
            hits: vec![0; cells * 2],
            last_hit_tick: vec![0; cells * 2],
            tick: 0,
            break_nonce: 0,
            epoch: 1,
            damage_revision: 1,
            damaged: Vec::new(),
        }
    }

    pub fn reset(&mut self, name: &str, generation_id: u64) -> Result<(), NameError> {
        let world = World::generate(name, generation_id)?;
        self.world = world;
        self.world.clear_crops();
        self.info = WorldInfo {
            name: name.trim().to_ascii_uppercase(),
            generation_id,
            generator_version: self.world.generator_version(),
        };
        self.revision = self.revision.wrapping_add(1).max(1);
        self.foreground_revision.fill(self.revision);
        self.background_revision.fill(self.revision);
        self.hits.fill(0);
        self.last_hit_tick.fill(0);
        self.damaged.clear();
        self.bump_damage();
        self.break_nonce = 0;
        self.epoch = self.epoch.wrapping_add(1).max(1);
        Ok(())
    }

    pub fn info(&self) -> &WorldInfo {
        &self.info
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn tile_revision(&self, layer: u8, index: usize) -> u64 {
        if layer == LAYER_BACKGROUND {
            self.background_revision[index]
        } else {
            self.foreground_revision[index]
        }
    }

    pub fn set_tile(&mut self, layer: u8, x: u16, y: u16, tile: u16) -> bool {
        if !self.world.set_tile(layer, x, y, tile) {
            return false;
        }
        self.mark_tile_changed(layer, x, y);
        true
    }

    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    pub fn damage_revision(&self) -> u64 {
        self.damage_revision
    }

    pub fn tile_hits(&self, layer: u8, x: u16, y: u16) -> u16 {
        if layer > LAYER_BACKGROUND || x >= WORLD_WIDTH || y >= WORLD_HEIGHT {
            return 0;
        }
        let cells = (WORLD_WIDTH * WORLD_HEIGHT) as usize;
        let idx = (layer as usize) * cells + (y as usize) * (WORLD_WIDTH as usize) + x as usize;
        self.hits[idx]
    }

    pub fn tile_at(&self, layer: u8, x: u16, y: u16) -> Option<u16> {
        self.world.tile(layer, x, y)
    }

    pub fn is_protected(&self, x: u16, y: u16) -> bool {
        game_core::is_protected(x, y)
    }

    pub fn tick_action_cooldown(&mut self) {
        self.tick = self.tick.saturating_add(1);
        tick_action_cooldown(&mut self.action_cooldown);
        self.expire_damage();
        self.advance_crops();
    }

    fn advance_crops(&mut self) {
        let mut changed = Vec::new();
        self.world
            .advance_crops_with(self.tick, |x, y| changed.push((x, y)));
        for (x, y) in changed {
            self.mark_tile_changed(LAYER_BACKGROUND, x, y);
        }
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn crop_at(&self, x: u16, y: u16) -> Option<PlantedCrop> {
        self.world.crop_at(x, y)
    }

    /// Plant the selected seed on an empty foreground tile grounded on Dirt.
    /// The crop's growth clock starts at the current fixed simulation tick.
    pub fn plant_dirt_seed_at(
        &mut self,
        inventory: &mut Inventory,
        player: &PlayerState,
        x: u16,
        y: u16,
    ) -> Result<u16, ActionError> {
        let seed_item = inventory.selected_stack().item;
        let tile = plant_dirt_seed(
            &mut self.world,
            inventory,
            player,
            LAYER_BACKGROUND,
            x,
            y,
            &mut self.action_cooldown,
        )?;
        self.world.plant_crop(
            x,
            y,
            PlantedCrop {
                seed_item,
                planted_at_tick: self.tick,
            },
        );
        self.mark_tile_changed(LAYER_BACKGROUND, x, y);
        Ok(tile)
    }

    fn bump_damage(&mut self) {
        self.damage_revision = self.damage_revision.wrapping_add(1).max(1);
    }

    fn remove_damaged(&mut self, idx: usize) {
        if let Some(pos) = self.damaged.iter().position(|&entry| entry == idx) {
            self.damaged.swap_remove(pos);
        }
    }

    fn expire_damage(&mut self) {
        if self.damaged.is_empty() {
            return;
        }
        let cells = (WORLD_WIDTH * WORLD_HEIGHT) as usize;
        let mut kept = Vec::with_capacity(self.damaged.len());
        let mut changed = false;
        for idx in core::mem::take(&mut self.damaged) {
            let layer = (idx / cells) as u8;
            let cell = idx % cells;
            let x = (cell % WORLD_WIDTH as usize) as u16;
            let y = (cell / WORLD_WIDTH as usize) as u16;
            let restore_ticks = self
                .world
                .tile(layer, x, y)
                .and_then(block_metadata)
                .map_or(8 * FIXED_UPDATE_HZ, |meta| {
                    u64::from(meta.restore_inactive_seconds) * FIXED_UPDATE_HZ
                });
            if self.hits[idx] == 0 {
                continue;
            }
            if self.tick.saturating_sub(self.last_hit_tick[idx]) > restore_ticks {
                self.hits[idx] = 0;
                changed = true;
            } else {
                kept.push(idx);
            }
        }
        self.damaged = kept;
        if changed {
            self.bump_damage();
        }
    }

    pub fn hit_block_at(
        &mut self,
        player: &PlayerState,
        layer: u8,
        x: u16,
        y: u16,
    ) -> Result<HitResult, ActionError> {
        if layer > LAYER_BACKGROUND {
            return Err(ActionError::InvalidLayer);
        }
        if x >= WORLD_WIDTH || y >= WORLD_HEIGHT {
            return Err(ActionError::OutOfBounds);
        }
        let cells = (WORLD_WIDTH * WORLD_HEIGHT) as usize;
        let idx = (layer as usize) * cells + (y as usize) * (WORLD_WIDTH as usize) + x as usize;
        let restore_ticks = self
            .world
            .tile(layer, x, y)
            .and_then(block_metadata)
            .map_or(8 * FIXED_UPDATE_HZ, |meta| {
                u64::from(meta.restore_inactive_seconds) * FIXED_UPDATE_HZ
            });
        if self.hits[idx] > 0 && self.tick.saturating_sub(self.last_hit_tick[idx]) > restore_ticks {
            self.hits[idx] = 0;
            self.remove_damaged(idx);
            self.bump_damage();
        }
        let was_undamaged = self.hits[idx] == 0;
        let mut progress = self.hits[idx];
        let mut cooldown = self.action_cooldown;
        let result = hit_block(
            &mut self.world,
            player,
            layer,
            x,
            y,
            &mut cooldown,
            &mut progress,
            self.break_nonce,
        );
        let result = result?;
        self.action_cooldown = cooldown;
        self.last_hit_tick[idx] = self.tick;
        match result {
            HitResult::Progress { .. } => {
                if was_undamaged && progress > 0 {
                    self.damaged.push(idx);
                }
                self.hits[idx] = progress;
                self.bump_damage();
            }
            HitResult::Broken(_) => {
                self.hits[idx] = 0;
                self.remove_damaged(idx);
                if layer == LAYER_BACKGROUND {
                    self.world.clear_crop(x, y);
                }
                self.break_nonce = self.break_nonce.wrapping_add(1);
                self.bump_damage();
                self.mark_tile_changed(layer, x, y);
            }
        }
        Ok(result)
    }

    pub fn place_block_at(
        &mut self,
        inventory: &mut Inventory,
        player: &PlayerState,
        layer: u8,
        x: u16,
        y: u16,
    ) -> Result<u16, ActionError> {
        let tile = place_block(
            &mut self.world,
            inventory,
            player,
            layer,
            x,
            y,
            &mut self.action_cooldown,
        )?;
        self.mark_tile_changed(layer, x, y);
        Ok(tile)
    }

    fn mark_tile_changed(&mut self, layer: u8, x: u16, y: u16) {
        self.revision = self.revision.wrapping_add(1).max(1);
        let idx = (y as usize) * (WORLD_WIDTH as usize) + x as usize;
        if layer == LAYER_BACKGROUND {
            self.background_revision[idx] = self.revision;
        } else {
            let width = WORLD_WIDTH as usize;
            let rev = self.revision;
            self.foreground_revision[idx] = rev;
            if y > 0 {
                self.foreground_revision[idx - width] = rev;
            }
            if y + 1 < WORLD_HEIGHT {
                self.foreground_revision[idx + width] = rev;
            }
            if x > 0 {
                self.foreground_revision[idx - 1] = rev;
            }
            if x + 1 < WORLD_WIDTH {
                self.foreground_revision[idx + 1] = rev;
            }
        }
    }
}

impl TileQuery for WorldState {
    fn tile(&self, x: u16, y: u16) -> Option<u16> {
        self.world.tile(LAYER_FOREGROUND, x, y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::{BreakDrop, DIRT_CROP_GROW_TICKS, DIRT_CROP_SPROUT_TICKS, SPAWN_X, SPAWN_Y};
    use game_protocol::{
        ITEM_DIRT, ITEM_DIRT_SEED, TILE_AIR, TILE_CROP_GROWING, TILE_CROP_MATURE, TILE_CROP_SPROUT,
        TILE_DIRT,
    };

    #[test]
    fn hit_damage_progress_expires_after_inactivity() {
        let mut world = WorldState::new("BLOCKFOLK", 1);
        let player = PlayerState::spawn();
        let tx = SPAWN_X + 1;
        let ty = SPAWN_Y - 1;
        assert!(world.set_tile(LAYER_FOREGROUND, tx, ty, TILE_DIRT));
        let rev0 = world.damage_revision();
        let first = world
            .hit_block_at(&player, LAYER_FOREGROUND, tx, ty)
            .unwrap();
        assert!(matches!(
            first,
            HitResult::Progress {
                hits: 1,
                hits_needed: 3
            }
        ));
        assert!(world.damage_revision() > rev0);
        assert_eq!(world.tile_hits(LAYER_FOREGROUND, tx, ty), 1);

        for _ in 0..15 {
            world.tick_action_cooldown();
        }
        for _ in 0..520 {
            world.tick_action_cooldown();
        }
        assert_eq!(world.tile_hits(LAYER_FOREGROUND, tx, ty), 0);
        let rev1 = world.damage_revision();
        let again = world
            .hit_block_at(&player, LAYER_FOREGROUND, tx, ty)
            .unwrap();
        assert!(matches!(again, HitResult::Progress { hits: 1, .. }));
        assert!(world.damage_revision() > rev1);
    }

    fn crop_fixture() -> (WorldState, PlayerState, Inventory) {
        let mut world = WorldState::new("BLOCKFOLK", 1);
        world.set_tile(LAYER_FOREGROUND, 20, 19, TILE_AIR);
        world.set_tile(LAYER_BACKGROUND, 20, 19, TILE_AIR);
        world.set_tile(LAYER_FOREGROUND, 20, 20, TILE_DIRT);
        world.set_tile(LAYER_BACKGROUND, 20, 20, TILE_DIRT);
        let player = PlayerState {
            x: 20 * game_core::FIXED_ONE,
            y: 18 * game_core::FIXED_ONE,
            vx: 0,
            vy: 0,
            grounded: false,
        };
        let mut inventory = Inventory::new();
        inventory.add(ITEM_DIRT_SEED, 2).unwrap();
        (world, player, inventory)
    }

    #[test]
    fn planted_crop_grows_on_simulation_ticks() {
        let (mut world, player, mut inventory) = crop_fixture();
        assert_eq!(
            world.plant_dirt_seed_at(&mut inventory, &player, 20, 19),
            Ok(TILE_CROP_SPROUT)
        );
        assert_eq!(inventory.slots()[0].quantity, 1);
        assert_eq!(
            world.tile_at(LAYER_BACKGROUND, 20, 19),
            Some(TILE_CROP_SPROUT)
        );
        assert_eq!(world.crop_at(20, 19).unwrap().planted_at_tick, 0);

        for _ in 0..DIRT_CROP_SPROUT_TICKS - 1 {
            world.tick_action_cooldown();
        }
        assert_eq!(
            world.tile_at(LAYER_BACKGROUND, 20, 19),
            Some(TILE_CROP_SPROUT)
        );
        world.tick_action_cooldown();
        assert_eq!(
            world.tile_at(LAYER_BACKGROUND, 20, 19),
            Some(TILE_CROP_GROWING)
        );
        while world.tick() < DIRT_CROP_GROW_TICKS - 1 {
            world.tick_action_cooldown();
        }
        assert_eq!(
            world.tile_at(LAYER_BACKGROUND, 20, 19),
            Some(TILE_CROP_GROWING)
        );
        world.tick_action_cooldown();
        assert_eq!(
            world.tile_at(LAYER_BACKGROUND, 20, 19),
            Some(TILE_CROP_MATURE)
        );
        let rev = world.revision();
        world.tick_action_cooldown();
        assert_eq!(world.revision(), rev);
        assert_eq!(
            world.tile_at(LAYER_BACKGROUND, 20, 19),
            Some(TILE_CROP_MATURE)
        );
    }

    #[test]
    fn mature_crop_harvest_drops_once_and_never_regrows() {
        let (mut world, player, mut inventory) = crop_fixture();
        world
            .plant_dirt_seed_at(&mut inventory, &player, 20, 19)
            .unwrap();
        for _ in 0..DIRT_CROP_GROW_TICKS {
            world.tick_action_cooldown();
        }
        let result = world
            .hit_block_at(&player, LAYER_BACKGROUND, 20, 19)
            .unwrap();
        assert_eq!(
            result,
            HitResult::Broken(BreakDrop {
                item: ITEM_DIRT,
                quantity: 1,
                seed_item: Some(ITEM_DIRT_SEED),
                seed_quantity: 1,
            })
        );
        assert_eq!(world.tile_at(LAYER_BACKGROUND, 20, 19), Some(TILE_AIR));
        assert!(world.crop_at(20, 19).is_none());
        assert_eq!(world.tile_at(LAYER_BACKGROUND, 20, 20), Some(TILE_DIRT));
        for _ in 0..DIRT_CROP_GROW_TICKS + 15 {
            world.tick_action_cooldown();
        }
        assert_eq!(world.tile_at(LAYER_BACKGROUND, 20, 19), Some(TILE_AIR));
        assert_eq!(
            world.hit_block_at(&player, LAYER_BACKGROUND, 20, 19),
            Err(ActionError::Empty)
        );
    }

    #[test]
    fn reset_clears_crops_and_blocks_growth() {
        let (mut world, player, mut inventory) = crop_fixture();
        world
            .plant_dirt_seed_at(&mut inventory, &player, 20, 19)
            .unwrap();
        assert!(world.crop_at(20, 19).is_some());
        world.reset("BLOCKFOLK", 2).unwrap();
        assert!(world.crop_at(20, 19).is_none());
        for _ in 0..DIRT_CROP_GROW_TICKS + 10 {
            world.tick_action_cooldown();
        }
        assert!(!matches!(
            world.tile_at(LAYER_BACKGROUND, 20, 19),
            Some(TILE_CROP_SPROUT | TILE_CROP_GROWING | TILE_CROP_MATURE)
        ));
    }

    #[test]
    fn tile_change_invalidates_four_neighbor_exposure_masks() {
        let mut world = WorldState::new("BLOCKFOLK", 1);
        let x = 50u16;
        let y = 39u16;
        assert!(world.set_tile(LAYER_FOREGROUND, x, y, TILE_AIR));
        let rev = world.revision();
        let idx = |x: u16, y: u16| (y as usize) * WORLD_WIDTH as usize + x as usize;
        for (nx, ny) in [(x, y), (x, y - 1), (x, y + 1), (x - 1, y), (x + 1, y)] {
            assert_eq!(world.tile_revision(LAYER_FOREGROUND, idx(nx, ny)), rev);
        }
    }
}
