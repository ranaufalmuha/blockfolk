use bevy::prelude::*;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.06, 0.08, 0.12)))
            .add_systems(Startup, spawn_smoke_scene);
    }
}

fn spawn_smoke_scene(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn(Sprite::from_color(
        Color::srgb(0.4, 0.75, 0.35),
        Vec2::splat(64.0),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_boots_in_minimal_app() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(WorldPlugin);
        app.update();
        let mut cameras = app.world_mut().query::<&Camera2d>();
        assert_eq!(cameras.iter(app.world()).count(), 1);
        let mut sprites = app.world_mut().query::<&Sprite>();
        assert_eq!(sprites.iter(app.world()).count(), 1);
    }
}
