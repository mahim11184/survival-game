use bevy::prelude::*;

mod player;
mod survival;
mod world;

#[bevy_main]
pub fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.48, 0.68, 0.84)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Survival Game".into(),
                resolution: (1280.0_f32, 720.0_f32).into(),
                resizable: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins((world::WorldPlugin, player::PlayerPlugin, survival::SurvivalPlugin))
        .run();
}
