use bevy::prelude::*;
use game_protocol::{
    LAYER_BACKGROUND, LAYER_FOREGROUND, TILE_AIR, TILE_BOUNDARY, TILE_DIRT, TILE_LAVA, TILE_ROCK,
    WORLD_HEIGHT, WORLD_WIDTH,
};

use super::gameplay::WorldState;

pub const TILE_SIZE: f32 = 32.0;
pub const DIRT_VARIANTS: usize = 4;
pub const DIRT_TOP_VARIANTS: usize = 4;
pub const ROCK_VARIANTS: usize = 2;
pub const LAVA_FRAMES: usize = 4;
const BG_Z: f32 = -1.0;
const FG_Z: f32 = 0.0;
const BOUNDARY_COLOR: Color = Color::srgb(0.22, 0.18, 0.3);
const BACKGROUND_TINT: Color = Color::srgb(0.42, 0.45, 0.52);

#[derive(Resource)]
pub struct TileTextures {
    pub dirt: [Handle<Image>; DIRT_VARIANTS],
    pub dirt_top: [Handle<Image>; DIRT_TOP_VARIANTS],
    pub rock: [Handle<Image>; ROCK_VARIANTS],
    pub lava: [Handle<Image>; LAVA_FRAMES],
}

impl TileTextures {
    pub fn load(assets: &AssetServer) -> Self {
        let mut dirt = core::array::from_fn(|_| Handle::default());
        let mut dirt_top = core::array::from_fn(|_| Handle::default());
        let mut rock = core::array::from_fn(|_| Handle::default());
        let mut lava = core::array::from_fn(|_| Handle::default());
        for (i, handle) in dirt.iter_mut().enumerate() {
            *handle = assets.load(format!("textures/features/world/dirt_{i}.png"));
        }
        for (i, handle) in dirt_top.iter_mut().enumerate() {
            *handle = assets.load(format!("textures/features/world/dirt_top_{i}.png"));
        }
        for (i, handle) in rock.iter_mut().enumerate() {
            *handle = assets.load(format!("textures/features/world/rock_{i}.png"));
        }
        for (i, handle) in lava.iter_mut().enumerate() {
            *handle = assets.load(format!("textures/features/world/lava_{i}.png"));
        }
        Self {
            dirt,
            dirt_top,
            rock,
            lava,
        }
    }
}

#[derive(Resource)]
pub struct LavaAnimation {
    timer: Timer,
    frame: u8,
}

impl Default for LavaAnimation {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(0.16, TimerMode::Repeating),
            frame: 0,
        }
    }
}

#[derive(Component)]
pub struct LavaTile {
    pub phase: u8,
    pub layer: u8,
}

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

fn tile_variant(x: u16, y: u16, variants: usize) -> usize {
    let mut h = u64::from(x).wrapping_mul(374761393) ^ u64::from(y).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    (h as usize) % variants
}

pub fn load_tile_textures(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(TileTextures::load(&assets));
}

pub fn sync_tile_entities(
    mut commands: Commands,
    world: Res<WorldState>,
    textures: Res<TileTextures>,
    mut entities: ResMut<TileEntities>,
) {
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
                let z = if layer == LAYER_BACKGROUND {
                    BG_Z
                } else {
                    FG_Z
                };
                let tint = if layer == LAYER_BACKGROUND {
                    BACKGROUND_TINT
                } else {
                    Color::WHITE
                };
                let pos = tile_world_position(x, y);
                match tile {
                    TILE_DIRT => {
                        let exposed = layer == LAYER_FOREGROUND
                            && (y == 0
                                || world.tile_at(LAYER_FOREGROUND, x, y - 1) == Some(TILE_AIR));
                        let image = if exposed {
                            let variant = tile_variant(x, y, DIRT_TOP_VARIANTS);
                            textures.dirt_top[variant].clone()
                        } else {
                            let variant = tile_variant(x, y, DIRT_VARIANTS);
                            textures.dirt[variant].clone()
                        };
                        let entity = commands
                            .spawn((
                                Sprite {
                                    image,
                                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                                    color: tint,
                                    ..default()
                                },
                                Transform::from_xyz(pos.x, pos.y, z),
                                TileCell { layer, x, y },
                            ))
                            .id();
                        entities.slice_mut(layer)[idx] = Some(entity);
                    }
                    TILE_ROCK => {
                        let variant = tile_variant(x, y, ROCK_VARIANTS);
                        let entity = commands
                            .spawn((
                                Sprite {
                                    image: textures.rock[variant].clone(),
                                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                                    color: tint,
                                    ..default()
                                },
                                Transform::from_xyz(pos.x, pos.y, z),
                                TileCell { layer, x, y },
                            ))
                            .id();
                        entities.slice_mut(layer)[idx] = Some(entity);
                    }
                    TILE_LAVA => {
                        let phase = tile_variant(x, y, LAVA_FRAMES) as u8;
                        let entity = commands
                            .spawn((
                                Sprite {
                                    image: textures.lava[phase as usize].clone(),
                                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                                    color: tint,
                                    ..default()
                                },
                                Transform::from_xyz(pos.x, pos.y, z),
                                TileCell { layer, x, y },
                                LavaTile { phase, layer },
                            ))
                            .id();
                        entities.slice_mut(layer)[idx] = Some(entity);
                    }
                    TILE_BOUNDARY => {
                        let color = if layer == LAYER_BACKGROUND {
                            BOUNDARY_COLOR.mix(&Color::srgb(0.04, 0.05, 0.08), 0.55)
                        } else {
                            BOUNDARY_COLOR
                        };
                        let entity = commands
                            .spawn((
                                Sprite::from_color(color, Vec2::splat(TILE_SIZE)),
                                Transform::from_xyz(pos.x, pos.y, z),
                                TileCell { layer, x, y },
                            ))
                            .id();
                        entities.slice_mut(layer)[idx] = Some(entity);
                    }
                    _ => {}
                }
            }
        }
    }
}

pub fn animate_lava(
    time: Res<Time>,
    mut animation: ResMut<LavaAnimation>,
    textures: Res<TileTextures>,
    mut lava: Query<(&LavaTile, &mut Sprite)>,
) {
    animation.timer.tick(time.delta());
    if !animation.timer.just_finished() {
        return;
    }
    animation.frame = (animation.frame + 1) % LAVA_FRAMES as u8;
    for (lava, mut sprite) in &mut lava {
        let frame = ((animation.frame + lava.phase) % LAVA_FRAMES as u8) as usize;
        sprite.image = textures.lava[frame].clone();
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct TileCell {
    pub layer: u8,
    pub x: u16,
    pub y: u16,
}
