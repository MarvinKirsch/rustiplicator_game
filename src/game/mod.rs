use bevy::prelude::*;

mod state;

pub use state::GameState;

use crate::events::*;
use crate::resources::{create_default_skill_tree, GameData, MetaProgression};
use crate::systems::{self, ReplicationQueue};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .init_resource::<GameData>()
            .init_resource::<ReplicationQueue>()
            .init_resource::<MetaProgression>()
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

fn setup(mut commands: Commands, mut game_data: ResMut<GameData>, meta: Res<MetaProgression>) {
    commands.spawn(Camera2d::default());

    // Apply meta progression bonuses to starting resources
    game_data.resources.metal += meta.upgrades.starting_metal as f64 * 10.0;
    game_data.resources.energy += meta.upgrades.starting_energy as f64 * 10.0;

    // Start with initial units (plus meta bonuses)
    use crate::components::UnitType;
    let harvesters = 5 + meta.upgrades.starting_harvesters;
    let drones = 3 + meta.upgrades.starting_drones;
    game_data.units.add(UnitType::Harvester, harvesters);
    game_data.units.add(UnitType::Drone, drones);
}
