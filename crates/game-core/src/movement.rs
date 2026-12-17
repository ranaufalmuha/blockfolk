use game_protocol::{LAYER_FOREGROUND, TILE_AIR, WORLD_HEIGHT, WORLD_WIDTH};

use crate::World;
use crate::world::{SPAWN_X, SPAWN_Y};

pub const FIXED_ONE: i32 = 1024;
pub const PLAYER_HALF_WIDTH: i32 = 384;
pub const PLAYER_WIDTH: i32 = PLAYER_HALF_WIDTH * 2;
pub const PLAYER_HEIGHT: i32 = FIXED_ONE;
pub const PLAYER_REACH_UP: i32 = 2;
pub const PLAYER_REACH_SIDE: i32 = 2;
pub const PLAYER_REACH_DOWN: i32 = 2;
pub const MOVE_SPEED: i32 = 82;
pub const GRAVITY: i32 = 42;
pub const JUMP_VELOCITY: i32 = -620;
pub const MAX_FALL_SPEED: i32 = 760;
pub const MAX_SUBSTEP: i32 = 96;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerMetadata {
    pub width: i32,
    pub height: i32,
    pub reach_up: i32,
    pub reach_side: i32,
    pub reach_down: i32,
}

pub const PLAYER_METADATA: PlayerMetadata = PlayerMetadata {
    width: PLAYER_WIDTH,
    height: PLAYER_HEIGHT,
    reach_up: PLAYER_REACH_UP,
    reach_side: PLAYER_REACH_SIDE,
    reach_down: PLAYER_REACH_DOWN,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileBounds {
    pub min_x: i32,
    pub max_x: i32,
    pub min_y: i32,
    pub max_y: i32,
}

impl TileBounds {
    pub fn contains(&self, x: u16, y: u16) -> bool {
        let x = i32::from(x);
        let y = i32::from(y);
        x >= self.min_x && x <= self.max_x && y >= self.min_y && y <= self.max_y
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MovementInput {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerState {
    pub x: i32,
    pub y: i32,
    pub vx: i32,
    pub vy: i32,
    pub grounded: bool,
}

impl PlayerState {
    pub fn spawn() -> Self {
        Self {
            x: i32::from(SPAWN_X) * FIXED_ONE + FIXED_ONE / 2 - PLAYER_HALF_WIDTH,
            y: i32::from(SPAWN_Y) * FIXED_ONE - PLAYER_HEIGHT,
            vx: 0,
            vy: 0,
            grounded: false,
        }
    }

    pub fn step(&mut self, world: &World, input: MovementInput) {
        let direction = i32::from(input.right) - i32::from(input.left);
        self.vx = direction * MOVE_SPEED;
        if input.jump && self.grounded {
            self.vy = JUMP_VELOCITY;
            self.grounded = false;
        }
        self.vy = (self.vy + GRAVITY).min(MAX_FALL_SPEED);

        let hit_x = move_axis(world, &mut self.x, self.y, self.vx, true);
        if hit_x {
            self.vx = 0;
        }

        self.grounded = false;
        let hit_y = move_axis_with_y(world, self.x, &mut self.y, self.vy);
        if hit_y {
            if self.vy > 0 {
                self.grounded = true;
            }
            self.vy = 0;
        }
    }

    pub fn tile_position(&self) -> (i32, i32) {
        (
            (self.x + PLAYER_HALF_WIDTH).div_euclid(FIXED_ONE),
            self.y.div_euclid(FIXED_ONE),
        )
    }

    pub fn reach_bounds(&self, metadata: &PlayerMetadata) -> TileBounds {
        let (px, py) = self.tile_position();
        TileBounds {
            min_x: px - metadata.reach_side,
            max_x: px + metadata.reach_side,
            min_y: py - metadata.reach_up,
            max_y: py + metadata.reach_down,
        }
    }
}

fn move_axis(world: &World, pos: &mut i32, other: i32, delta: i32, horizontal: bool) -> bool {
    if delta == 0 {
        return false;
    }
    let mut remaining = delta;
    while remaining != 0 {
        let step = remaining.clamp(-MAX_SUBSTEP, MAX_SUBSTEP);
        let candidate = *pos + step;
        let blocked = if horizontal {
            collides(world, candidate, other)
        } else {
            collides(world, other, candidate)
        };
        if !blocked {
            *pos = candidate;
            remaining -= step;
            continue;
        }
        let dir = step.signum();
        for _ in 0..step.abs() {
            let next = *pos + dir;
            let blocked_one = if horizontal {
                collides(world, next, other)
            } else {
                collides(world, other, next)
            };
            if blocked_one {
                break;
            }
            *pos = next;
        }
        return true;
    }
    false
}

fn move_axis_with_y(world: &World, x: i32, y: &mut i32, delta: i32) -> bool {
    move_axis(world, y, x, delta, false)
}

pub fn collides(world: &World, x: i32, y: i32) -> bool {
    let min_x = x.div_euclid(FIXED_ONE);
    let max_x = (x + PLAYER_WIDTH - 1).div_euclid(FIXED_ONE);
    let min_y = y.div_euclid(FIXED_ONE);
    let max_y = (y + PLAYER_HEIGHT - 1).div_euclid(FIXED_ONE);
    for ty in min_y..=max_y {
        for tx in min_x..=max_x {
            if tx < 0 || ty < 0 || tx >= i32::from(WORLD_WIDTH) || ty >= i32::from(WORLD_HEIGHT) {
                return true;
            }
            let tile = world
                .tile(LAYER_FOREGROUND, tx as u16, ty as u16)
                .unwrap_or(TILE_AIR);
            if tile != TILE_AIR {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_protocol::{TILE_DIRT, TILE_ROCK};

    fn clear_world() -> World {
        let mut world = World::generate("BLOCKFOLK", 1).unwrap();
        for y in 0..WORLD_HEIGHT {
            for x in 0..WORLD_WIDTH {
                world.set_tile(LAYER_FOREGROUND, x, y, TILE_AIR);
            }
        }
        world
    }

    #[test]
    fn spawn_lands_and_stays_grounded_on_platform() {
        let world = World::generate("BLOCKFOLK", 1).unwrap();
        let mut player = PlayerState::spawn();
        for _ in 0..120 {
            player.step(&world, MovementInput::default());
        }
        assert!(player.grounded);
        assert_eq!(player.y, i32::from(SPAWN_Y) * FIXED_ONE - PLAYER_HEIGHT);
        let before = player;
        player.step(&world, MovementInput::default());
        assert_eq!(player.y, before.y);
    }

    #[test]
    fn floor_wall_and_ceiling_collision_are_stable() {
        let mut world = clear_world();
        for x in 0..20 {
            world.set_tile(LAYER_FOREGROUND, x, 10, TILE_DIRT);
        }
        for y in 0..10 {
            world.set_tile(LAYER_FOREGROUND, 12, y, TILE_ROCK);
            world.set_tile(LAYER_FOREGROUND, 5, y, TILE_ROCK);
        }
        for x in 5..=12 {
            world.set_tile(LAYER_FOREGROUND, x, 4, TILE_ROCK);
        }
        let mut player = PlayerState {
            x: 7 * FIXED_ONE,
            y: 5 * FIXED_ONE,
            vx: 0,
            vy: 0,
            grounded: false,
        };
        for _ in 0..60 {
            player.step(&world, MovementInput::default());
        }
        assert!(player.grounded);
        assert_eq!(player.y + PLAYER_HEIGHT, 10 * FIXED_ONE);

        for _ in 0..120 {
            player.step(
                &world,
                MovementInput {
                    right: true,
                    ..Default::default()
                },
            );
        }
        assert!(player.x + PLAYER_WIDTH <= 12 * FIXED_ONE);
        assert!(player.x + PLAYER_WIDTH > 12 * FIXED_ONE - MAX_SUBSTEP);

        let mut jumper = PlayerState {
            x: 7 * FIXED_ONE,
            y: 9 * FIXED_ONE - PLAYER_HEIGHT,
            vx: 0,
            vy: 0,
            grounded: true,
        };
        for _ in 0..30 {
            jumper.step(
                &world,
                MovementInput {
                    jump: true,
                    ..Default::default()
                },
            );
        }
        assert!(jumper.y >= 5 * FIXED_ONE);
    }

    #[test]
    fn high_fall_speed_does_not_tunnel() {
        let mut world = clear_world();
        for x in 0..20 {
            world.set_tile(LAYER_FOREGROUND, x, 20, TILE_ROCK);
        }
        let mut player = PlayerState {
            x: 7 * FIXED_ONE,
            y: 5 * FIXED_ONE,
            vx: 0,
            vy: MAX_FALL_SPEED,
            grounded: false,
        };
        for _ in 0..30 {
            player.step(&world, MovementInput::default());
        }
        assert_eq!(player.y + PLAYER_HEIGHT, 20 * FIXED_ONE);
        assert!(player.grounded);
    }

    #[test]
    fn world_bounds_cannot_be_crossed() {
        let mut world = clear_world();
        for x in 0..WORLD_WIDTH {
            world.set_tile(LAYER_FOREGROUND, x, 10, TILE_DIRT);
        }
        let mut player = PlayerState {
            x: 2 * FIXED_ONE,
            y: 10 * FIXED_ONE - PLAYER_HEIGHT,
            vx: 0,
            vy: 0,
            grounded: true,
        };
        for _ in 0..500 {
            player.step(
                &world,
                MovementInput {
                    left: true,
                    ..Default::default()
                },
            );
        }
        assert!(player.x >= 0);
        let mut right = PlayerState {
            x: 98 * FIXED_ONE,
            y: 10 * FIXED_ONE - PLAYER_HEIGHT,
            vx: 0,
            vy: 0,
            grounded: true,
        };
        for _ in 0..500 {
            right.step(
                &world,
                MovementInput {
                    right: true,
                    ..Default::default()
                },
            );
        }
        assert!(right.x + PLAYER_WIDTH <= i32::from(WORLD_WIDTH) * FIXED_ONE);
    }

    #[test]
    fn player_is_one_block_tall_with_directional_reach_metadata() {
        assert_eq!(PLAYER_HEIGHT, FIXED_ONE);
        assert_eq!(PLAYER_METADATA.height, FIXED_ONE);
        assert_eq!(PLAYER_METADATA.reach_up, 2);
        assert_eq!(PLAYER_METADATA.reach_side, 2);
        assert_eq!(PLAYER_METADATA.reach_down, 2);
        let player = PlayerState {
            x: 20 * FIXED_ONE,
            y: 18 * FIXED_ONE,
            vx: 0,
            vy: 0,
            grounded: true,
        };
        let bounds = player.reach_bounds(&PLAYER_METADATA);
        assert_eq!(
            bounds,
            TileBounds {
                min_x: 18,
                max_x: 22,
                min_y: 16,
                max_y: 20,
            }
        );
        assert!(bounds.contains(22, 20));
        assert!(bounds.contains(18, 16));
        assert!(!bounds.contains(23, 20));
        assert!(!bounds.contains(20, 21));
    }

    #[test]
    fn simulation_is_deterministic() {
        let world = World::generate("BLOCKFOLK", 1).unwrap();
        let mut a = PlayerState::spawn();
        let mut b = PlayerState::spawn();
        for tick in 0..300 {
            let input = MovementInput {
                left: tick % 40 < 15,
                right: tick % 40 >= 15 && tick % 40 < 30,
                jump: tick % 55 == 0,
            };
            a.step(&world, input);
            b.step(&world, input);
            assert_eq!(a, b);
        }
    }
}
