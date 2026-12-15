use bevy::color::Mix;
use bevy::prelude::*;
use game_protocol::{
    LAYER_BACKGROUND, LAYER_FOREGROUND, TILE_AIR, TILE_BOUNDARY, TILE_DIRT, TILE_LAVA, TILE_ROCK,
    WORLD_HEIGHT, WORLD_WIDTH,
};

use super::gameplay::WorldState;

pub const TILE_SIZE: f32 = 32.0;
const BG_Z: f32 = -1.0;
const FG_Z: f32 = 0.0;

#[derive(Resource)]
pub struct TileEntities {
    foreground: Vec<Option<Entity>>,
    background: Vec<Option<Entity>>,
    seen_revision: [Vec<u64>; 2],
    initialized: bool,
}

impl Default for TileEntities {
    fn default() -> Self {
        let cells = (WORLD_WIDTH * WORLD_HEIGHT) as usize;
        Self {
            foreground: vec![None; cells],
            background: vec![None; cells],
            seen_revision: [vec![0; cells], vec![0; cells]],
            initialized: false,
        }
    }
}

impl TileEntities {
    fn slice_mut(&mut self, layer: u8) -> &mut Vec<Option<Entity>> {
        if layer == LAYER_BACKGROUND {
            &mut self.background
        } else {
            &mut self.foreground
        }
    }
}

pub fn tile_world_position(x: u16, y: u16) -> Vec2 {
    Vec2::new(
        x as f32 * TILE_SIZE + TILE_SIZE * 0.5,
        (WORLD_HEIGHT as f32 - 1.0 - y as f32) * TILE_SIZE + TILE_SIZE * 0.5,
    )
}

pub fn tile_color(tile: u16, layer: u8) -> Option<Color> {
    let base = match tile {
        TILE_DIRT => Color::srgb(0.55, 0.36, 0.2),
        TILE_ROCK => Color::srgb(0.45, 0.47, 0.52),
        TILE_LAVA => Color::srgb(0.95, 0.35, 0.1),
        TILE_BOUNDARY => Color::srgb(0.22, 0.18, 0.3),
        TILE_AIR => return None,
        _ => return None,
    };
    if layer == LAYER_BACKGROUND {
        Some(base.mix(&Color::srgb(0.04, 0.05, 0.08), 0.55))
    } else {
        Some(base)
    }
}

pub fn sync_tile_entities(
    mut commands: Commands,
    world: Res<WorldState>,
    mut entities: ResMut<TileEntities>,
) {
    if entities.initialized
        && world.revision()
            == entities.seen_revision[0]
                .first()
                .copied()
                .unwrap_or(0)
                .max(entities.seen_revision[1].first().copied().unwrap_or(0))
    {
        // Revision is tracked per tile; fall through to fast skip using a global marker.
    }
    let global_seen = entities.initialized
        && world.revision() == entities.seen_revision[0].iter().copied().max().unwrap_or(0)
        && world.revision() == entities.seen_revision[1].iter().copied().max().unwrap_or(0);
    if global_seen {
        return;
    }
    entities.initialized = true;
    for layer in [LAYER_BACKGROUND, LAYER_FOREGROUND] {
        for y in 0..WORLD_HEIGHT {
            for x in 0..WORLD_WIDTH {
                let idx = (y as usize) * (WORLD_WIDTH as usize) + x as usize;
                let revision = world.tile_revision(layer, idx);
                if entities.seen_revision[layer as usize][idx] == revision {
                    continue;
                }
                entities.seen_revision[layer as usize][idx] = revision;
                if let Some(old) = entities.slice_mut(layer)[idx].take() {
                    commands.entity(old).despawn();
                }
                let tile = world.tile_at(layer, x, y).unwrap_or(TILE_AIR);
                if let Some(color) = tile_color(tile, layer) {
                    let z = if layer == LAYER_BACKGROUND {
                        BG_Z
                    } else {
                        FG_Z
                    };
                    let pos = tile_world_position(x, y);
                    let entity = commands
                        .spawn((
                            Sprite::from_color(color, Vec2::splat(TILE_SIZE)),
                            Transform::from_xyz(pos.x, pos.y, z),
                            TileCell { layer, x, y },
                        ))
                        .id();
                    entities.slice_mut(layer)[idx] = Some(entity);
                }
            }
        }
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct TileCell {
    pub layer: u8,
    pub x: u16,
    pub y: u16,
}
