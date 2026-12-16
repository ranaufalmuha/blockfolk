use bevy::prelude::*;
use game_core::{
    FIXED_ONE, MovementInput, PLAYER_HALF_WIDTH, PLAYER_HEIGHT, PLAYER_WIDTH, PlayerState,
};
use game_protocol::{WORLD_HEIGHT, WORLD_WIDTH};

use crate::features::world::WorldState;
use crate::features::world::presentation::TILE_SIZE;
use crate::shared::audio::play_sfx;

const PIXELS_PER_UNIT: f32 = TILE_SIZE / FIXED_ONE as f32;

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

#[derive(Component)]
pub struct PlayerAvatar;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerView>()
            .add_systems(Startup, spawn_avatar)
            .add_systems(FixedUpdate, step_player)
            .add_systems(Update, (sync_avatar_transform, follow_camera).chain());
    }
}

fn spawn_avatar(mut commands: Commands) {
    commands.spawn((
        PlayerAvatar,
        Sprite::from_color(
            Color::srgb(0.95, 0.78, 0.3),
            Vec2::new(
                PLAYER_WIDTH as f32 * PIXELS_PER_UNIT,
                PLAYER_HEIGHT as f32 * PIXELS_PER_UNIT,
            ),
        ),
        Transform::from_xyz(0.0, 0.0, 1.0),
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
    mut avatars: Query<&mut Transform, With<PlayerAvatar>>,
) {
    let pos = avatar_screen_position(&player.state);
    for mut transform in &mut avatars {
        transform.translation.x = pos.x;
        transform.translation.y = pos.y;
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
    windows: Query<&Window>,
    mut cameras: Query<&mut Transform, (With<Camera2d>, Without<PlayerAvatar>)>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let pos = avatar_screen_position(&player.state);
    let half_view = Vec2::new(window.width() * 0.5, window.height() * 0.5);
    let max_x = WORLD_WIDTH as f32 * TILE_SIZE;
    let max_y = WORLD_HEIGHT as f32 * TILE_SIZE;
    let x = clamp_axis(pos.x, half_view.x, max_x);
    let y = clamp_axis(pos.y, half_view.y, max_y);
    for mut transform in &mut cameras {
        transform.translation.x = x;
        transform.translation.y = y;
    }
}
