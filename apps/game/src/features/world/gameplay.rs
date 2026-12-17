use bevy::prelude::*;
use game_core::{
    ActionError, HitResult, Inventory, NameError, PlayerState, World, block_metadata, hit_block,
    place_block, tick_action_cooldown,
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
        }
    }

    pub fn reset(&mut self, name: &str, generation_id: u64) -> Result<(), NameError> {
        let world = World::generate(name, generation_id)?;
        self.world = world;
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

    pub fn tile_at(&self, layer: u8, x: u16, y: u16) -> Option<u16> {
        self.world.tile(layer, x, y)
    }

    pub fn is_protected(&self, x: u16, y: u16) -> bool {
        game_core::is_protected(x, y)
    }

    pub fn tick_action_cooldown(&mut self) {
        self.tick = self.tick.saturating_add(1);
        tick_action_cooldown(&mut self.action_cooldown);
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
        if self.tick.saturating_sub(self.last_hit_tick[idx]) > restore_ticks {
            self.hits[idx] = 0;
        }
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
        self.hits[idx] = progress;
        self.last_hit_tick[idx] = self.tick;
        if matches!(result, HitResult::Broken(_)) {
            self.break_nonce = self.break_nonce.wrapping_add(1);
            self.mark_tile_changed(layer, x, y);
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
            self.foreground_revision[idx] = self.revision;
            if y + 1 < WORLD_HEIGHT {
                let below = (y as usize + 1) * (WORLD_WIDTH as usize) + x as usize;
                self.foreground_revision[below] = self.revision;
            }
        }
    }
}

impl TileQuery for WorldState {
    fn tile(&self, x: u16, y: u16) -> Option<u16> {
        self.world.tile(LAYER_FOREGROUND, x, y)
    }
}
