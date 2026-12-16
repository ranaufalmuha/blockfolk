use bevy::prelude::*;

use crate::features::inventory::InventoryPlugin;
use crate::features::player::PlayerPlugin;
use crate::features::world::WorldPlugin;

use super::navigator::{AppState, NavigatorPlugin};
use super::world_flow::handle_block_actions;

pub fn run() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Blockfolk — Offline Preview".into(),
                canvas: Some("#bevy".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins((WorldPlugin, PlayerPlugin, InventoryPlugin, NavigatorPlugin))
        .add_systems(
            Update,
            handle_block_actions.run_if(in_state(AppState::InWorld)),
        )
        .run();
}
