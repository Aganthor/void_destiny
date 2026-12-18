use avian2d::prelude::*;
use bevy::prelude::*;
use bevy_ecs_tiled::prelude::*;

pub struct WorldMapPlugin;

impl Plugin for WorldMapPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(TiledPlugin::default())
            .add_plugins(TiledPhysicsPlugin::<TiledPhysicsAvianBackend>::default())
            .add_plugins(PhysicsPlugins::default().with_length_unit(100.0))
            .add_systems(Startup, (startup, setup_world_map));
    }
}

fn startup(mut commands: Commands) {
    //commands.spawn(Camera2d::default());
}

fn setup_world_map(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Load a map then spawn it
    commands.spawn((
        // Only the [`TiledMap`] component is actually required to spawn a map.
        TiledMap(asset_server.load("tiled_map_assets/begin_game_spawn_cave.tmx")),
        //TiledMap(asset_server.load("tiled_map_assets/overworld_map.tmx")),
        // But you can add extra components to change the defaults settings and how
        // your map is actually displayed
        TilemapAnchor::Center,
    ));
}
