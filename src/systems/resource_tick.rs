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

    // Passive energy regeneration (base + per harvester)
    // Energy is a key resource for unit building
    let base_energy = 2.0;  // Base energy per second
    let harvester_energy = 0.3;  // Additional per harvester
    let energy_regen = (base_energy + harvester_count * harvester_energy) * delta;
    game_data.resources.energy += energy_regen;

    // Converter units: Convert biomass to metal
    let converter_count = game_data.units.get(UnitType::Converter) as f64;
    if converter_count > 0.0 {
        // Each converter converts 8 biomass to 2 metal per second (4:1 ratio)
        let conversion_rate = 8.0;  // Biomass consumed per converter per second
        let biomass_to_convert = converter_count * conversion_rate * delta;

        // Only convert if we have excess biomass (more than 20)
        if game_data.resources.biomass > 20.0 {
            let actual_conversion = biomass_to_convert.min(game_data.resources.biomass - 20.0);
            game_data.resources.biomass -= actual_conversion;
            game_data.resources.metal += actual_conversion * 0.25;  // 4:1 ratio (8 biomass -> 2 metal)
        }
    }
}
