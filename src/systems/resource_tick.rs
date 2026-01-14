use bevy::prelude::*;

use crate::components::UnitType;
use crate::resources::GameData;

/// System that handles idle resource accumulation
pub fn resource_tick(mut game_data: ResMut<GameData>, time: Res<Time>) {
    let delta = time.delta_secs_f64();

    // Update play time
    game_data.stats.play_time_seconds += delta;

    // Calculate resource generation based on units
    let harvester_count = game_data.units.get(UnitType::Harvester) as f64;

    // Base rates per harvester per second (slowed down)
    let biomass_rate = 0.3;
    let metal_rate = 0.15;

    // Generate resources
    let biomass_gain = harvester_count * biomass_rate * delta;
    let metal_gain = harvester_count * metal_rate * delta;

    game_data.resources.biomass += biomass_gain;
    game_data.resources.metal += metal_gain;

    // Track stats
    game_data.stats.total_biomass_harvested += biomass_gain;
    game_data.stats.total_metal_harvested += metal_gain;

    // Passive energy regeneration (simulating energy collection)
    let energy_regen = 0.5 * delta;
    game_data.resources.energy += energy_regen;
}
