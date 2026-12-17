use bevy::prelude::*;

use super::gameplay::WorldState;
use super::presentation::{
    CrackEntities, LavaAnimation, TileEntities, animate_lava, load_tile_textures,
    sync_crack_overlays, sync_tile_entities,
};

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.06, 0.08, 0.12)))
            .insert_resource(WorldState::new("BLOCKFOLK", 1))
            .init_resource::<TileEntities>()
            .init_resource::<CrackEntities>()
            .init_resource::<LavaAnimation>()
            .add_systems(Startup, (spawn_camera, load_tile_textures))
            .add_systems(FixedUpdate, tick_cooldown)
            .add_systems(
                Update,
                (sync_tile_entities, sync_crack_overlays, animate_lava),
            );
    }
}

fn tick_cooldown(mut world: ResMut<WorldState>) {
    world.tick_action_cooldown();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera2d, Transform::from_xyz(1600.0, 960.0, 0.0)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_plugin_boots_in_minimal_app_with_two_layers() {
        use bevy::asset::AssetApp;
        use bevy::image::Image;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Image>()
            .add_plugins(WorldPlugin);
        app.update();
        app.update();
        let mut sprites = app.world_mut().query::<(&Sprite, &Transform)>();
        let count = sprites.iter(app.world()).count();
        assert!(count > 100);
        assert!(count < 12000);
        let mut layers = app
            .world_mut()
            .query::<&crate::features::world::presentation::TileCell>();
        let mut fg = 0;
        let mut bg = 0;
        for cell in layers.iter(app.world()) {
            if cell.layer == game_protocol::LAYER_FOREGROUND {
                fg += 1;
            } else {
                bg += 1;
            }
        }
        assert!(fg > 0);
        assert!(bg > 0);
    }
}
