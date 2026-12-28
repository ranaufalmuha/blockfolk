#![cfg_attr(not(test), no_std)]

pub const PROTOCOL_VERSION: u8 = 1;

pub const WORLD_WIDTH: u16 = 100;
pub const WORLD_HEIGHT: u16 = 60;
pub const CHUNK_SIDE: u16 = 8;
pub const CHUNKS_X: u16 = 13;
pub const CHUNKS_Y: u16 = 8;
pub const MAX_PLAYERS: u8 = 100;

pub const TILE_AIR: u16 = 0;
pub const TILE_DIRT: u16 = 1;
pub const TILE_ROCK: u16 = 2;
pub const TILE_LAVA: u16 = 3;
pub const TILE_BOUNDARY: u16 = 4;
pub const TILE_CROP_SPROUT: u16 = 5;
pub const TILE_CROP_GROWING: u16 = 6;
pub const TILE_CROP_MATURE: u16 = 7;
pub const TILE_DOOR: u16 = 8;
pub const TILE_BEDROCK: u16 = 9;

pub fn is_crop_tile(tile: u16) -> bool {
    matches!(
        tile,
        TILE_CROP_SPROUT | TILE_CROP_GROWING | TILE_CROP_MATURE
    )
}

pub const ITEM_NONE: u16 = 0;
pub const ITEM_DIRT: u16 = 1;
pub const ITEM_ROCK: u16 = 2;
pub const ITEM_LAVA: u16 = 3;
pub const ITEM_DIRT_SEED: u16 = 4;

pub const LAYER_FOREGROUND: u8 = 0;
pub const LAYER_BACKGROUND: u8 = 1;

pub const OPCODE_TILE_CHANGE: u8 = 2;

pub const MAX_STACK_QUANTITY: u16 = 99;
pub const INVENTORY_SLOTS: usize = 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtocolError {
    VersionMismatch,
    UnknownOpcode,
    InvalidLength,
    InvalidLayer,
    OutOfBounds,
    InvalidItem,
    Overflow,
}

pub fn item_for_tile(tile: u16) -> Option<u16> {
    match tile {
        TILE_DIRT => Some(ITEM_DIRT),
        TILE_ROCK => Some(ITEM_ROCK),
        TILE_LAVA => Some(ITEM_LAVA),
        _ => None,
    }
}

pub fn tile_for_item(item: u16) -> Option<u16> {
    match item {
        ITEM_DIRT => Some(TILE_DIRT),
        ITEM_ROCK => Some(TILE_ROCK),
        ITEM_LAVA => Some(TILE_LAVA),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileChange {
    pub layer: u8,
    pub x: u16,
    pub y: u16,
    pub tile: u16,
}

impl TileChange {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        if self.layer != LAYER_FOREGROUND && self.layer != LAYER_BACKGROUND {
            return Err(ProtocolError::InvalidLayer);
        }
        if self.x >= WORLD_WIDTH || self.y >= WORLD_HEIGHT {
            return Err(ProtocolError::OutOfBounds);
        }
        Ok(())
    }

    pub fn encode(&self) -> Result<[u8; 9], ProtocolError> {
        self.validate()?;
        let mut out = [0u8; 9];
        out[0] = PROTOCOL_VERSION;
        out[1] = OPCODE_TILE_CHANGE;
        out[2] = self.layer;
        out[3..5].copy_from_slice(&self.x.to_le_bytes());
        out[5..7].copy_from_slice(&self.y.to_le_bytes());
        out[7..9].copy_from_slice(&self.tile.to_le_bytes());
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, ProtocolError> {
        if bytes.len() != 9 {
            return Err(ProtocolError::InvalidLength);
        }
        if bytes[0] != PROTOCOL_VERSION {
            return Err(ProtocolError::VersionMismatch);
        }
        if bytes[1] != OPCODE_TILE_CHANGE {
            return Err(ProtocolError::UnknownOpcode);
        }
        let change = Self {
            layer: bytes[2],
            x: u16::from_le_bytes([bytes[3], bytes[4]]),
            y: u16::from_le_bytes([bytes[5], bytes[6]]),
            tile: u16::from_le_bytes([bytes[7], bytes[8]]),
        };
        change.validate()?;
        Ok(change)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_change_golden_bytes() {
        let change = TileChange {
            layer: LAYER_FOREGROUND,
            x: 2,
            y: 3,
            tile: TILE_ROCK,
        };
        let bytes = change.encode().unwrap();
        assert_eq!(bytes, [1, 2, 0, 2, 0, 3, 0, 2, 0]);
        assert_eq!(TileChange::decode(&bytes), Ok(change));
        assert_eq!(TileChange::decode(&bytes).unwrap().x, 2);
    }

    #[test]
    fn rejects_invalid_wire_inputs() {
        let valid = TileChange {
            layer: LAYER_BACKGROUND,
            x: 99,
            y: 59,
            tile: TILE_LAVA,
        }
        .encode()
        .unwrap();
        assert_eq!(
            TileChange::decode(&valid[..8]),
            Err(ProtocolError::InvalidLength)
        );
        assert_eq!(
            TileChange::decode(&[0; 10]),
            Err(ProtocolError::InvalidLength)
        );
        let mut wrong_version = valid;
        wrong_version[0] = 9;
        assert_eq!(
            TileChange::decode(&wrong_version),
            Err(ProtocolError::VersionMismatch)
        );
        let mut wrong_opcode = valid;
        wrong_opcode[1] = 255;
        assert_eq!(
            TileChange::decode(&wrong_opcode),
            Err(ProtocolError::UnknownOpcode)
        );
        let out = TileChange {
            layer: LAYER_FOREGROUND,
            x: 100,
            y: 0,
            tile: TILE_AIR,
        };
        assert_eq!(out.validate(), Err(ProtocolError::OutOfBounds));
    }

    #[test]
    fn item_tile_mapping_roundtrips_only_common_blocks() {
        for (tile, item) in [
            (TILE_DIRT, ITEM_DIRT),
            (TILE_ROCK, ITEM_ROCK),
            (TILE_LAVA, ITEM_LAVA),
        ] {
            assert_eq!(item_for_tile(tile), Some(item));
            assert_eq!(tile_for_item(item), Some(tile));
        }
        assert_eq!(item_for_tile(TILE_AIR), None);
        assert_eq!(item_for_tile(TILE_BOUNDARY), None);
        assert_eq!(tile_for_item(ITEM_NONE), None);
    }

    #[test]
    fn crop_tile_constants_are_distinct_and_not_block_mappings() {
        let crops = [TILE_CROP_SPROUT, TILE_CROP_GROWING, TILE_CROP_MATURE];
        let blocks = [
            TILE_AIR,
            TILE_DIRT,
            TILE_ROCK,
            TILE_LAVA,
            TILE_BOUNDARY,
            TILE_DOOR,
            TILE_BEDROCK,
        ];
        for (i, tile) in crops.iter().enumerate() {
            assert!(is_crop_tile(*tile));
            assert!(!blocks.contains(tile));
            assert_eq!(item_for_tile(*tile), None);
            assert_eq!(tile_for_item(*tile), None);
            for other in &crops[i + 1..] {
                assert_ne!(tile, other);
            }
        }
        for tile in blocks {
            assert!(!is_crop_tile(tile));
        }
        assert_eq!(
            (TILE_CROP_SPROUT, TILE_CROP_GROWING, TILE_CROP_MATURE),
            (5, 6, 7)
        );
    }
}
