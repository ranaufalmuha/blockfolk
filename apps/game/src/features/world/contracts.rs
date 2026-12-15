use game_protocol::WORLD_HEIGHT;

pub trait TileQuery {
    fn tile(&self, x: u16, y: u16) -> Option<u16>;
    fn is_solid(&self, x: u16, y: u16) -> bool {
        if x >= game_protocol::WORLD_WIDTH || y >= WORLD_HEIGHT {
            return true;
        }
        matches!(self.tile(x, y), Some(tile) if tile != game_protocol::TILE_AIR)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldInfo {
    pub name: String,
    pub generation_id: u64,
    pub generator_version: u16,
}
