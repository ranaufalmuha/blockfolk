pub mod contracts;
pub mod gameplay;
mod plugin;
pub mod presentation;

pub use contracts::{TileQuery, WorldInfo};
pub use gameplay::WorldState;
pub use plugin::WorldPlugin;
pub use presentation::{TILE_SIZE, tile_world_position};

pub const DIRT_DROP_TEXTURE: &str = "textures/features/world/dirt_mask_0.png";
pub const ROCK_DROP_TEXTURE: &str = "textures/features/world/rock_0.png";
pub const LAVA_DROP_TEXTURE: &str = "textures/features/world/lava_0.png";
