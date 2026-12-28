use bevy::prelude::*;
use game_protocol::{
    LAYER_BACKGROUND, LAYER_FOREGROUND, TILE_AIR, TILE_BEDROCK, TILE_BOUNDARY, TILE_CROP_GROWING,
    TILE_CROP_MATURE, TILE_CROP_SPROUT, TILE_DIRT, TILE_DOOR, TILE_LAVA, TILE_ROCK, WORLD_HEIGHT,
    WORLD_WIDTH,
};

use super::gameplay::WorldState;

pub const TILE_SIZE: f32 = 32.0;
pub const TILE_MASKS: usize = 16;
pub const TILE_VARIANTS: usize = 8;
pub const LAVA_FRAMES: usize = 4;
const ATLAS_TILE: f32 = 16.0;
pub const CRACK_STAGES: usize = 3;
const BG_Z: f32 = -1.0;
const FG_Z: f32 = 0.0;
const CRACK_FG_Z: f32 = 0.25;
const CRACK_BG_Z: f32 = -0.5;
const SKY_Z: f32 = -50.0;
const BACKGROUND_TINT: Color = Color::srgb(0.42, 0.45, 0.52);

#[derive(Resource)]
pub struct TileTextures {
    pub dirt: Handle<Image>,
    pub rock: Handle<Image>,
    pub lava: Handle<Image>,
    pub crack: [Handle<Image>; CRACK_STAGES],
    pub crops: Handle<Image>,
    pub boundary: Handle<Image>,
    pub door: Handle<Image>,
    pub bedrock: Handle<Image>,
    pub sky: Handle<Image>,
}

impl TileTextures {
    pub fn load(assets: &AssetServer) -> Self {
        let dirt = assets.load("textures/features/world/dirt_atlas.png");
        let rock = assets.load("textures/features/world/rock_atlas.png");
        let lava = assets.load("textures/features/world/lava_atlas.png");
        let crack = core::array::from_fn(|i| {
            assets.load(format!("textures/features/world/crack_{}.png", i + 1))
        });
        let crops = assets.load("textures/features/world/crops_atlas.png");
        let boundary = assets.load("textures/features/world/boundary.png");
        let door = assets.load("textures/features/world/door.png");
        let bedrock = assets.load("textures/features/world/bedrock.png");
        let sky = assets.load("textures/features/world/sky.png");
        Self {
            dirt,
            rock,
            lava,
            crack,
            crops,
            boundary,
            door,
            bedrock,
            sky,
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
    pub mask: u8,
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

#[derive(Resource)]
pub struct CrackEntities {
    entities: [Vec<Option<Entity>>; 2],
    stages: [Vec<u8>; 2],
    seen_revision: u64,
    initialized: bool,
}

impl Default for CrackEntities {
    fn default() -> Self {
        let cells = (WORLD_WIDTH * WORLD_HEIGHT) as usize;
        Self {
            entities: [vec![None; cells], vec![None; cells]],
            stages: [vec![0; cells], vec![0; cells]],
            seen_revision: 0,
            initialized: false,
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

fn exposure_mask(world: &WorldState, x: u16, y: u16, tile: u16, air_only: bool) -> usize {
    let exposed = |nx: u16, ny: u16| match world.tile_at(LAYER_FOREGROUND, nx, ny) {
        Some(neighbor) if air_only => neighbor == TILE_AIR,
        Some(neighbor) => neighbor != tile,
        None => true,
    };
    let mut mask = 0;
    if y == 0 || exposed(x, y - 1) {
        mask |= 1;
    }
    if x + 1 >= WORLD_WIDTH || exposed(x + 1, y) {
        mask |= 2;
    }
    if y + 1 >= WORLD_HEIGHT || exposed(x, y + 1) {
        mask |= 4;
    }
    if x == 0 || exposed(x - 1, y) {
        mask |= 8;
    }
    mask
}

fn tile_rect(col: usize, row: usize) -> Rect {
    Rect::new(
        col as f32 * ATLAS_TILE,
        row as f32 * ATLAS_TILE,
        (col + 1) as f32 * ATLAS_TILE,
        (row + 1) as f32 * ATLAS_TILE,
    )
}

fn crop_rect(stage: usize) -> Rect {
    tile_rect(stage, 0)
}

pub fn load_tile_textures(mut commands: Commands, assets: Res<AssetServer>) {
    let textures = TileTextures::load(&assets);
    commands.spawn((
        Sprite {
            image: textures.sky.clone(),
            custom_size: Some(Vec2::new(
                WORLD_WIDTH as f32 * TILE_SIZE,
                WORLD_HEIGHT as f32 * TILE_SIZE,
            )),
            ..default()
        },
        Transform::from_xyz(
            WORLD_WIDTH as f32 * TILE_SIZE * 0.5,
            WORLD_HEIGHT as f32 * TILE_SIZE * 0.5,
            SKY_Z,
        ),
    ));
    commands.insert_resource(textures);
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
                let variant = tile_variant(x, y, TILE_VARIANTS);
                match tile {
                    TILE_DIRT => {
                        let edge_mask = if layer == LAYER_FOREGROUND {
                            exposure_mask(&world, x, y, TILE_DIRT, true)
                        } else {
                            0
                        };
                        let entity = commands
                            .spawn((
                                Sprite {
                                    image: textures.dirt.clone(),
                                    rect: Some(tile_rect(variant, edge_mask)),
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
                        let edge_mask = if layer == LAYER_FOREGROUND {
                            exposure_mask(&world, x, y, TILE_ROCK, false)
                        } else {
                            0
                        };
                        let entity = commands
                            .spawn((
                                Sprite {
                                    image: textures.rock.clone(),
                                    rect: Some(tile_rect(variant, edge_mask)),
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
                        let edge_mask = if layer == LAYER_FOREGROUND {
                            exposure_mask(&world, x, y, TILE_LAVA, false)
                        } else {
                            0
                        };
                        let phase = tile_variant(x, y, LAVA_FRAMES) as u8;
                        let entity = commands
                            .spawn((
                                Sprite {
                                    image: textures.lava.clone(),
                                    rect: Some(tile_rect(phase as usize, edge_mask)),
                                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                                    color: tint,
                                    ..default()
                                },
                                Transform::from_xyz(pos.x, pos.y, z),
                                TileCell { layer, x, y },
                                LavaTile {
                                    phase,
                                    layer,
                                    mask: edge_mask as u8,
                                },
                            ))
                            .id();
                        entities.slice_mut(layer)[idx] = Some(entity);
                    }
                    TILE_CROP_SPROUT | TILE_CROP_GROWING | TILE_CROP_MATURE => {
                        let stage = match tile {
                            TILE_CROP_SPROUT => 0,
                            TILE_CROP_GROWING => 1,
                            _ => 2,
                        };
                        let crop_tint = if layer == LAYER_BACKGROUND {
                            Color::srgb(0.82, 0.88, 0.82)
                        } else {
                            tint
                        };
                        let entity = commands
                            .spawn((
                                Sprite {
                                    image: textures.crops.clone(),
                                    rect: Some(crop_rect(stage)),
                                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                                    color: crop_tint,
                                    ..default()
                                },
                                Transform::from_xyz(pos.x, pos.y, z + 0.1),
                                TileCell { layer, x, y },
                            ))
                            .id();
                        entities.slice_mut(layer)[idx] = Some(entity);
                    }
                    TILE_DOOR => {
                        if layer == LAYER_FOREGROUND {
                            let entity = commands
                                .spawn((
                                    Sprite {
                                        image: textures.door.clone(),
                                        custom_size: Some(Vec2::new(TILE_SIZE, TILE_SIZE * 2.0)),
                                        color: Color::WHITE,
                                        ..default()
                                    },
                                    Transform::from_xyz(pos.x, pos.y + TILE_SIZE * 0.5, z + 0.2),
                                    TileCell { layer, x, y },
                                ))
                                .id();
                            entities.slice_mut(layer)[idx] = Some(entity);
                        }
                    }
                    TILE_BEDROCK => {
                        if layer == LAYER_FOREGROUND {
                            let entity = commands
                                .spawn((
                                    Sprite {
                                        image: textures.bedrock.clone(),
                                        custom_size: Some(Vec2::splat(TILE_SIZE)),
                                        color: Color::WHITE,
                                        ..default()
                                    },
                                    Transform::from_xyz(pos.x, pos.y, z),
                                    TileCell { layer, x, y },
                                ))
                                .id();
                            entities.slice_mut(layer)[idx] = Some(entity);
                        }
                    }
                    TILE_BOUNDARY => {
                        let entity = commands
                            .spawn((
                                Sprite {
                                    image: textures.boundary.clone(),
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
                    _ => {}
                }
            }
        }
    }
}

pub fn sync_crack_overlays(
    mut commands: Commands,
    world: Res<WorldState>,
    textures: Res<TileTextures>,
    mut cracks: ResMut<CrackEntities>,
) {
    if cracks.initialized && cracks.seen_revision == world.damage_revision() {
        return;
    }
    cracks.initialized = true;
    cracks.seen_revision = world.damage_revision();
    for layer in [LAYER_BACKGROUND, LAYER_FOREGROUND] {
        for y in 0..WORLD_HEIGHT {
            for x in 0..WORLD_WIDTH {
                let idx = (y as usize) * (WORLD_WIDTH as usize) + x as usize;
                let stage = world.tile_hits(layer, x, y).min(CRACK_STAGES as u16) as u8;
                if cracks.stages[layer as usize][idx] == stage {
                    continue;
                }
                cracks.stages[layer as usize][idx] = stage;
                if let Some(old) = cracks.entities[layer as usize][idx].take() {
                    commands.entity(old).despawn();
                }
                if stage == 0 {
                    continue;
                }
                let pos = tile_world_position(x, y);
                let z = if layer == LAYER_BACKGROUND {
                    CRACK_BG_Z
                } else {
                    CRACK_FG_Z
                };
                let entity = commands
                    .spawn((
                        Sprite {
                            image: textures.crack[(stage - 1) as usize].clone(),
                            custom_size: Some(Vec2::splat(TILE_SIZE)),
                            ..default()
                        },
                        Transform::from_xyz(pos.x, pos.y, z),
                    ))
                    .id();
                cracks.entities[layer as usize][idx] = Some(entity);
            }
        }
    }
}

pub fn animate_lava(
    time: Res<Time>,
    mut animation: ResMut<LavaAnimation>,
    mut lava: Query<(&LavaTile, &mut Sprite)>,
) {
    animation.timer.tick(time.delta());
    if !animation.timer.just_finished() {
        return;
    }
    animation.frame = (animation.frame + 1) % LAVA_FRAMES as u8;
    for (lava, mut sprite) in &mut lava {
        let frame = ((animation.frame + lava.phase) % LAVA_FRAMES as u8) as usize;
        sprite.rect = Some(tile_rect(frame, lava.mask as usize));
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct TileCell {
    pub layer: u8,
    pub x: u16,
    pub y: u16,
}
