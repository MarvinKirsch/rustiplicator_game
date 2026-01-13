use bevy::prelude::*;

mod state;

pub use state::GameState;

use crate::events::*;
use crate::resources::{create_default_skill_tree, GameData};
use crate::systems::{self, ReplicationQueue};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .init_resource::<GameData>()
            .init_resource::<ReplicationQueue>()
            .insert_resource(create_default_skill_tree())
            // Events
            .add_message::<LaunchWaveEvent>()
            .add_message::<CombatResolvedEvent>()
            .add_message::<SkillUnlockedEvent>()
            .add_message::<ResourceChangeEvent>()
            .add_message::<RequestReplicationEvent>()
            // Systems
            .add_systems(Startup, setup)
            .add_systems(
                Update,
                (systems::resource_tick, systems::replication)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

fn setup(mut commands: Commands, mut game_data: ResMut<GameData>) {
    commands.spawn(Camera2d::default());

    // Start with some initial units
    use crate::components::UnitType;
    game_data.units.add(UnitType::Harvester, 5);
    game_data.units.add(UnitType::Drone, 3);
}
