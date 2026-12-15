use bevy::prelude::*;
use game_core::{NameError, World};
use game_protocol::{LAYER_BACKGROUND, LAYER_FOREGROUND, WORLD_HEIGHT, WORLD_WIDTH};

use super::contracts::{TileQuery, WorldInfo};

#[derive(Resource)]
pub struct WorldState {
    world: World,
    info: WorldInfo,
    revision: u64,
    foreground_revision: Vec<u64>,
    background_revision: Vec<u64>,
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
        self.revision = self.revision.wrapping_add(1).max(1);
        let idx = (y as usize) * (WORLD_WIDTH as usize) + x as usize;
        if layer == LAYER_BACKGROUND {
            self.background_revision[idx] = self.revision;
        } else {
            self.foreground_revision[idx] = self.revision;
        }
        true
    }

    pub fn tile_at(&self, layer: u8, x: u16, y: u16) -> Option<u16> {
        self.world.tile(layer, x, y)
    }

    pub fn is_protected(&self, x: u16, y: u16) -> bool {
        game_core::is_protected(x, y)
    }
}

impl TileQuery for WorldState {
    fn tile(&self, x: u16, y: u16) -> Option<u16> {
        self.world.tile(LAYER_FOREGROUND, x, y)
    }
}
