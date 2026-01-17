#![allow(dead_code)]  // Placeholder code for future use

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::components::UnitType;

/// Main game state resource containing all persistent data
#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct GameData {
    pub resources: Resources,
    pub units: UnitCounts,
    pub stats: GameStats,
    pub unlocks: Unlocks,
}

impl Default for GameData {
    fn default() -> Self {
        Self {
            resources: Resources::default(),
            units: UnitCounts::default(),
            stats: GameStats::default(),
            unlocks: Unlocks::default(),
        }
    }
}

/// All resource types the swarm can accumulate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resources {
    pub biomass: f64,
    pub metal: f64,
    pub energy: f64,
    pub rare_elements: f64,
    pub data: f64,
}

impl Default for Resources {
    fn default() -> Self {
        Self {
            biomass: 100.0,
            metal: 50.0,
            energy: 200.0,
            rare_elements: 0.0,
            data: 0.0,
        }
    }
}

impl Resources {
    pub fn can_afford(&self, cost: &ResourceCost) -> bool {
        self.biomass >= cost.biomass
            && self.metal >= cost.metal
            && self.energy >= cost.energy
            && self.rare_elements >= cost.rare_elements
            && self.data >= cost.data
    }

    pub fn spend(&mut self, cost: &ResourceCost) -> bool {
        if self.can_afford(cost) {
            self.biomass -= cost.biomass;
            self.metal -= cost.metal;
            self.energy -= cost.energy;
            self.rare_elements -= cost.rare_elements;
            self.data -= cost.data;
            true
        } else {
            false
        }
    }

    pub fn add(&mut self, amount: &ResourceCost) {
        self.biomass += amount.biomass;
        self.metal += amount.metal;
        self.energy += amount.energy;
        self.rare_elements += amount.rare_elements;
        self.data += amount.data;
    }
}

/// Cost for purchasing/building things
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResourceCost {
    pub biomass: f64,
    pub metal: f64,
    pub energy: f64,
    pub rare_elements: f64,
    pub data: f64,
}

impl ResourceCost {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn biomass(mut self, amount: f64) -> Self {
        self.biomass = amount;
        self
    }

    pub fn metal(mut self, amount: f64) -> Self {
        self.metal = amount;
        self
    }

    pub fn energy(mut self, amount: f64) -> Self {
        self.energy = amount;
        self
    }
}

/// Current unit counts by type
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UnitCounts {
    pub counts: HashMap<UnitType, u32>,
}

impl UnitCounts {
    pub fn get(&self, unit_type: UnitType) -> u32 {
        *self.counts.get(&unit_type).unwrap_or(&0)
    }

    pub fn add(&mut self, unit_type: UnitType, amount: u32) {
        *self.counts.entry(unit_type).or_insert(0) += amount;
    }

    pub fn remove(&mut self, unit_type: UnitType, amount: u32) -> bool {
        if let Some(count) = self.counts.get_mut(&unit_type) {
            if *count >= amount {
                *count -= amount;
                return true;
            }
        }
        false
    }

    pub fn total(&self) -> u32 {
        self.counts.values().sum()
    }
}

/// Overall game statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GameStats {
    pub total_biomass_harvested: f64,
    pub total_metal_harvested: f64,
    pub total_units_produced: u64,
    pub total_units_lost: u64,
    pub total_enemies_destroyed: u64,
    pub worlds_consumed: u32,
    pub play_time_seconds: f64,
}

/// Tracks what features/units are unlocked
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Unlocks {
    pub unit_types: Vec<UnitType>,
    pub skill_ids: Vec<String>,
}

impl Default for Unlocks {
    fn default() -> Self {
        Self {
            unit_types: vec![UnitType::Harvester, UnitType::Drone],
            skill_ids: vec![],
        }
    }
}
