use bevy::asset::{AssetMetaCheck, AssetPlugin};
use bevy::image::{ImagePlugin, ImageSamplerDescriptor};
use bevy::prelude::*;

use crate::features::inventory::InventoryPlugin;
use crate::features::player::PlayerPlugin;
use crate::features::world::WorldPlugin;

use super::navigator::{AppState, NavigatorPlugin};
use super::world_flow::{
    despawn_hover_edges, handle_block_actions, spawn_hover_edges, update_action_toast,
    update_ground_drops, update_hover_edges,
};

fn asset_plugin() -> AssetPlugin {
    let plugin = AssetPlugin {
        // Trunk serve answers missing `*.meta` with HTTP 200 index.html fallback;
        // Bevy would fail to parse it and skip the real image asset.
        meta_check: AssetMetaCheck::Never,
        ..default()
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        return AssetPlugin {
            file_path: format!("{}/assets", env!("CARGO_MANIFEST_DIR")),
            ..plugin
        };
    }
    #[cfg(target_arch = "wasm32")]
    plugin
}

pub fn run() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Blockfolk — Offline Preview".into(),
                        canvas: Some("#bevy".into()),
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(asset_plugin())
                .set(
                    ImagePlugin::default().with_default_sampler(ImageSamplerDescriptor::nearest()),
                ),
        )
        .add_plugins((WorldPlugin, PlayerPlugin, InventoryPlugin, NavigatorPlugin))
        .add_systems(OnEnter(AppState::InWorld), spawn_hover_edges)
        .add_systems(OnExit(AppState::InWorld), despawn_hover_edges)
        .add_systems(
            Update,
            (
                update_hover_edges,
                update_ground_drops,
                update_action_toast,
                handle_block_actions,
            )
                .run_if(in_state(AppState::InWorld)),
        )
        .run();
}
