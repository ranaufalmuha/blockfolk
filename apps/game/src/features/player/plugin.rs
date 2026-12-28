use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use game_core::{
    FIXED_ONE, MovementInput, PLAYER_HALF_WIDTH, PLAYER_HEIGHT, PLAYER_WIDTH, PlayerState,
};
use game_protocol::{WORLD_HEIGHT, WORLD_WIDTH};

use crate::features::world::WorldState;
use crate::features::world::presentation::TILE_SIZE;
use crate::shared::audio::play_sfx;

const PIXELS_PER_UNIT: f32 = TILE_SIZE / FIXED_ONE as f32;
const PLAYER_ATLAS: &str = "textures/features/player/player_atlas.png";
const SHADOW_TEXTURE: &str = "textures/features/player/player_shadow.png";
const FRAME_W: f32 = 24.0;
const FRAME_H: f32 = 32.0;
const IDLE_FRAMES: [usize; 2] = [0, 1];
const WALK_FRAMES: [usize; 4] = [2, 3, 4, 5];
const JUMP_FRAME: usize = 6;
const FALL_FRAME: usize = 7;
const PUNCH_FRAMES: [usize; 2] = [8, 9];
const MIN_ZOOM: f32 = 0.65;
const MAX_ZOOM: f32 = 2.6;
const ZOOM_STEP: f32 = 0.12;
const DEFAULT_ZOOM: f32 = 1.2;
const PUNCH_TIME: f32 = 0.18;

#[derive(Resource)]
pub struct PlayerView {
    pub state: PlayerState,
}

impl Default for PlayerView {
    fn default() -> Self {
        Self {
            state: PlayerState::spawn(),
        }
    }
}

#[derive(Resource)]
pub struct CameraZoom {
    pub target: f32,
    pub current: f32,
}

impl Default for CameraZoom {
    fn default() -> Self {
        Self {
            target: DEFAULT_ZOOM,
            current: DEFAULT_ZOOM,
        }
    }
}

#[derive(Resource)]
struct PlayerAnimation {
    facing_left: bool,
    punch_left: f32,
}

impl Default for PlayerAnimation {
    fn default() -> Self {
        Self {
            facing_left: false,
            punch_left: 0.0,
        }
    }
}

#[derive(Component)]
pub struct PlayerAvatar;

#[derive(Component)]
struct PlayerShadow;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerView>()
            .init_resource::<CameraZoom>()
            .init_resource::<PlayerAnimation>()
            .add_systems(Startup, spawn_avatar)
            .add_systems(FixedUpdate, step_player)
            .add_systems(
                Update,
                (
                    animate_player,
                    update_camera_zoom,
                    sync_avatar_transform,
                    follow_camera,
                )
                    .chain(),
            );
    }
}

fn frame_rect(frame: usize) -> Rect {
    Rect::new(
        frame as f32 * FRAME_W,
        0.0,
        (frame + 1) as f32 * FRAME_W,
        FRAME_H,
    )
}

fn spawn_avatar(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn((
        PlayerAvatar,
        Sprite {
            image: assets.load(PLAYER_ATLAS),
            rect: Some(frame_rect(IDLE_FRAMES[0])),
            custom_size: Some(Vec2::new(
                PLAYER_WIDTH as f32 * PIXELS_PER_UNIT,
                PLAYER_HEIGHT as f32 * PIXELS_PER_UNIT,
            )),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1.0),
    ));
    commands.spawn((
        PlayerShadow,
        Sprite {
            image: assets.load(SHADOW_TEXTURE),
            custom_size: Some(Vec2::new(PLAYER_WIDTH as f32 * PIXELS_PER_UNIT, 8.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.95),
    ));
}

fn step_player(
    world: Res<WorldState>,
    mut player: ResMut<PlayerView>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let input = MovementInput {
        left: keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft),
        right: keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight),
        jump: keys.pressed(KeyCode::Space) || keys.pressed(KeyCode::KeyW),
    };
    let jumped = input.jump && player.state.grounded;
    player.state.step(world.world(), input);
    if jumped {
        play_sfx("jump");
    }
}

fn animate_player(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    player: Res<PlayerView>,
    mut animation: ResMut<PlayerAnimation>,
    mut sprites: Query<&mut Sprite, With<PlayerAvatar>>,
) {
    if mouse.just_pressed(MouseButton::Left) {
        animation.punch_left = PUNCH_TIME;
    }
    animation.punch_left = (animation.punch_left - time.delta_secs()).max(0.0);
    if player.state.vx < 0 {
        animation.facing_left = true;
    } else if player.state.vx > 0 {
        animation.facing_left = false;
    }

    let moving = player.state.vx != 0;
    let airborne = !player.state.grounded;
    let elapsed = time.elapsed_secs();
    let frame = if animation.punch_left > 0.0 {
        if animation.punch_left > PUNCH_TIME * 0.5 {
            PUNCH_FRAMES[0]
        } else {
            PUNCH_FRAMES[1]
        }
    } else if airborne {
        if player.state.vy < 0 {
            JUMP_FRAME
        } else {
            FALL_FRAME
        }
    } else if moving {
        let idx = ((elapsed * 9.0) as usize) % WALK_FRAMES.len();
        WALK_FRAMES[idx]
    } else {
        let idx = ((elapsed * 2.2) as usize) % IDLE_FRAMES.len();
        IDLE_FRAMES[idx]
    };
    let rect = frame_rect(frame);

    for mut sprite in &mut sprites {
        if sprite.rect != Some(rect) {
            sprite.rect = Some(rect);
        }
        sprite.flip_x = animation.facing_left;
    }
}

fn update_camera_zoom(
    time: Res<Time>,
    mut wheel: MessageReader<MouseWheel>,
    mut zoom: ResMut<CameraZoom>,
) {
    let mut scroll = 0.0f32;
    for event in wheel.read() {
        scroll += match event.unit {
            MouseScrollUnit::Line => event.y,
            MouseScrollUnit::Pixel => event.y / 40.0,
        };
    }
    if scroll != 0.0 {
        zoom.target = (zoom.target * (-scroll * ZOOM_STEP).exp()).clamp(MIN_ZOOM, MAX_ZOOM);
    }
    let blend = 1.0 - (-14.0 * time.delta_secs()).exp();
    zoom.current += (zoom.target - zoom.current) * blend;
    if (zoom.current - zoom.target).abs() < 0.001 {
        zoom.current = zoom.target;
    }
}

fn avatar_screen_position(state: &PlayerState) -> Vec2 {
    let center_x = state.x + PLAYER_HALF_WIDTH;
    let center_y = state.y + PLAYER_HEIGHT / 2;
    Vec2::new(
        center_x as f32 * PIXELS_PER_UNIT,
        WORLD_HEIGHT as f32 * TILE_SIZE - center_y as f32 * PIXELS_PER_UNIT,
    )
}

fn sync_avatar_transform(
    player: Res<PlayerView>,
    mut avatars: Query<&mut Transform, (With<PlayerAvatar>, Without<PlayerShadow>)>,
    mut shadows: Query<&mut Transform, (With<PlayerShadow>, Without<PlayerAvatar>)>,
) {
    let pos = avatar_screen_position(&player.state);
    for mut transform in &mut avatars {
        transform.translation.x = pos.x;
        transform.translation.y = pos.y;
    }
    let feet_y = pos.y - PLAYER_HEIGHT as f32 * PIXELS_PER_UNIT * 0.5;
    for mut transform in &mut shadows {
        transform.translation.x = pos.x;
        transform.translation.y = feet_y - 1.0;
    }
}

fn clamp_axis(pos: f32, half_view: f32, world_size: f32) -> f32 {
    if world_size <= half_view * 2.0 {
        world_size * 0.5
    } else {
        pos.clamp(half_view, world_size - half_view)
    }
}

fn follow_camera(
    player: Res<PlayerView>,
    zoom: Res<CameraZoom>,
    windows: Query<&Window>,
    mut cameras: Query<
        (&mut Transform, &mut Projection),
        (With<Camera2d>, Without<PlayerAvatar>, Without<PlayerShadow>),
    >,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let pos = avatar_screen_position(&player.state);
    let scale = zoom.current.max(MIN_ZOOM);
    let half_view = Vec2::new(window.width() * 0.5, window.height() * 0.5) * scale;
    let max_x = WORLD_WIDTH as f32 * TILE_SIZE;
    let max_y = WORLD_HEIGHT as f32 * TILE_SIZE;
    let x = clamp_axis(pos.x, half_view.x, max_x);
    let y = clamp_axis(pos.y, half_view.y, max_y);
    for (mut transform, mut projection) in &mut cameras {
        if let Projection::Orthographic(ortho) = &mut *projection {
            ortho.scale = scale;
        }
        transform.translation.x = x;
        transform.translation.y = y;
    }
}
