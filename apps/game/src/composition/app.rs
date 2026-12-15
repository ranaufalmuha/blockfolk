use bevy::prelude::*;

use crate::features::inventory::InventoryPlugin;
use crate::features::player::PlayerPlugin;
use crate::features::world::WorldPlugin;

use super::navigator::NavigatorPlugin;
use super::world_flow::handle_block_actions;

pub fn run() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Blockfolk — Offline Preview".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((WorldPlugin, PlayerPlugin, InventoryPlugin, NavigatorPlugin))
        .add_systems(Update, handle_block_actions)
        .run();
}
