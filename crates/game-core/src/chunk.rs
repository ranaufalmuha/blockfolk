use game_protocol::{
    CHUNK_SIDE, CHUNKS_X, CHUNKS_Y, LAYER_BACKGROUND, LAYER_FOREGROUND, TILE_AIR, WORLD_HEIGHT,
    WORLD_WIDTH,
};

use crate::World;

const CELLS: usize = (CHUNK_SIDE * CHUNK_SIDE) as usize;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub x: u16,
    pub y: u16,
    foreground: [u16; CELLS],
    background: [u16; CELLS],
}

impl Chunk {
    pub fn from_world(world: &World, chunk_x: u16, chunk_y: u16) -> Option<Self> {
        if chunk_x >= CHUNKS_X || chunk_y >= CHUNKS_Y {
            return None;
        }
        let mut chunk = Self {
            x: chunk_x,
            y: chunk_y,
            foreground: [TILE_AIR; CELLS],
            background: [TILE_AIR; CELLS],
        };
        for ly in 0..CHUNK_SIDE {
            for lx in 0..CHUNK_SIDE {
                let Some((x, y)) = global_coords(chunk_x, chunk_y, lx, ly) else {
                    continue;
                };
                chunk.foreground[local_index(lx, ly)] =
                    world.tile(LAYER_FOREGROUND, x, y).unwrap_or(TILE_AIR);
                chunk.background[local_index(lx, ly)] =
                    world.tile(LAYER_BACKGROUND, x, y).unwrap_or(TILE_AIR);
            }
        }
        Some(chunk)
    }

    pub fn tile(&self, layer: u8, local_x: u16, local_y: u16) -> Option<u16> {
        let idx = checked_local_index(local_x, local_y)?;
        let (_, _) = global_coords(self.x, self.y, local_x, local_y)?;
        let layer_tiles = if layer == LAYER_BACKGROUND {
            &self.background
        } else if layer == LAYER_FOREGROUND {
            &self.foreground
        } else {
            return None;
        };
        Some(layer_tiles[idx])
    }

    pub fn set_tile(&mut self, layer: u8, local_x: u16, local_y: u16, tile: u16) -> bool {
        let Some(idx) = checked_local_index(local_x, local_y) else {
            return false;
        };
        if global_coords(self.x, self.y, local_x, local_y).is_none() {
            return false;
        }
        if layer == LAYER_BACKGROUND {
            self.background[idx] = tile;
        } else if layer == LAYER_FOREGROUND {
            self.foreground[idx] = tile;
        } else {
            return false;
        }
        true
    }

    pub fn foreground(&self) -> &[u16; CELLS] {
        &self.foreground
    }

    pub fn background(&self) -> &[u16; CELLS] {
        &self.background
    }
}

pub fn local_index(local_x: u16, local_y: u16) -> usize {
    (local_y * CHUNK_SIDE + local_x) as usize
}

fn checked_local_index(local_x: u16, local_y: u16) -> Option<usize> {
    (local_x < CHUNK_SIDE && local_y < CHUNK_SIDE).then(|| local_index(local_x, local_y))
}

pub fn global_coords(chunk_x: u16, chunk_y: u16, local_x: u16, local_y: u16) -> Option<(u16, u16)> {
    if chunk_x >= CHUNKS_X || chunk_y >= CHUNKS_Y || local_x >= CHUNK_SIDE || local_y >= CHUNK_SIDE
    {
        return None;
    }
    let x = chunk_x * CHUNK_SIDE + local_x;
    let y = chunk_y * CHUNK_SIDE + local_y;
    (x < WORLD_WIDTH && y < WORLD_HEIGHT).then_some((x, y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_protocol::TILE_DIRT;

    #[test]
    fn all_6000_positions_roundtrip_through_chunks() {
        let world = World::generate("BLOCKFOLK", 3).unwrap();
        let mut count = 0;
        for cy in 0..CHUNKS_Y {
            for cx in 0..CHUNKS_X {
                let chunk = Chunk::from_world(&world, cx, cy).unwrap();
                for ly in 0..CHUNK_SIDE {
                    for lx in 0..CHUNK_SIDE {
                        if let Some((x, y)) = global_coords(cx, cy, lx, ly) {
                            assert_eq!(x / CHUNK_SIDE, cx);
                            assert_eq!(y / CHUNK_SIDE, cy);
                            assert_eq!(x % CHUNK_SIDE, lx);
                            assert_eq!(y % CHUNK_SIDE, ly);
                            assert_eq!(
                                chunk.tile(LAYER_FOREGROUND, lx, ly),
                                world.tile(LAYER_FOREGROUND, x, y)
                            );
                            assert_eq!(
                                chunk.tile(LAYER_BACKGROUND, lx, ly),
                                world.tile(LAYER_BACKGROUND, x, y)
                            );
                            count += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(count, (WORLD_WIDTH * WORLD_HEIGHT) as usize);
    }

    #[test]
    fn exactly_104_chunks_and_padding_is_protected() {
        let world = World::generate("BLOCKFOLK", 3).unwrap();
        let mut chunks = 0;
        for cy in 0..CHUNKS_Y {
            for cx in 0..CHUNKS_X {
                chunks += 1;
                assert!(Chunk::from_world(&world, cx, cy).is_some());
            }
        }
        assert_eq!(chunks, 104);
        assert!(Chunk::from_world(&world, CHUNKS_X, 0).is_none());

        let mut edge = Chunk::from_world(&world, CHUNKS_X - 1, CHUNKS_Y - 1).unwrap();
        assert!(edge.set_tile(LAYER_FOREGROUND, 0, 0, TILE_DIRT));
        assert!(!edge.set_tile(LAYER_FOREGROUND, 4, 0, TILE_DIRT));
        assert!(!edge.set_tile(LAYER_FOREGROUND, 0, 4, TILE_DIRT));
        assert_eq!(edge.tile(LAYER_FOREGROUND, 4, 0), None);
        assert_eq!(edge.tile(LAYER_FOREGROUND, 0, 4), None);
        assert_eq!(edge.tile(LAYER_FOREGROUND, 8, 0), None);
    }
}
