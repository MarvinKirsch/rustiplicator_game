use bevy::prelude::*;

mod components;
mod events;
mod game;
mod resources;
mod systems;
mod ui;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Replicator Swarm".to_string(),
                resolution: (1280u32, 720u32).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(game::GamePlugin)
        .add_plugins(ui::HudPlugin)
        .add_plugins(ui::SkillTreePlugin)
        .add_plugins(systems::WavePlugin)
        .run();
}
