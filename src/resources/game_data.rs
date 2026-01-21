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

/// Meta progression that persists across runs
#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct MetaProgression {
    /// Legacy Points earned from previous runs
    pub legacy_points: u64,
    /// Total Legacy Points ever earned (for tracking)
    pub total_legacy_earned: u64,
    /// Highest wave reached across all runs
    pub best_wave: u32,
    /// Total runs completed
    pub total_runs: u32,
    /// Permanent upgrades purchased with Legacy Points
    pub upgrades: MetaUpgrades,
}

impl Default for MetaProgression {
    fn default() -> Self {
        Self {
            legacy_points: 0,
            total_legacy_earned: 0,
            best_wave: 0,
            total_runs: 0,
            upgrades: MetaUpgrades::default(),
        }
    }
}

impl MetaProgression {
    /// Calculate Legacy Points earned from a run
    pub fn calculate_run_reward(wave_reached: u32, enemies_killed: u64) -> u64 {
        // Base reward from waves (exponential scaling)
        let wave_reward = if wave_reached > 0 {
            (wave_reached as u64).pow(2)
        } else {
            0
        };

        // Bonus from kills (linear)
        let kill_reward = enemies_killed / 5;

        wave_reward + kill_reward
    }

    /// Apply end-of-run rewards
    pub fn end_run(&mut self, wave_reached: u32, enemies_killed: u64) {
        let reward = Self::calculate_run_reward(wave_reached, enemies_killed);
        self.legacy_points += reward;
        self.total_legacy_earned += reward;
        self.total_runs += 1;
        if wave_reached > self.best_wave {
            self.best_wave = wave_reached;
        }
    }
}

/// Permanent upgrades that affect all future runs
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MetaUpgrades {
    /// +10 starting metal per level
    pub starting_metal: u32,
    /// +10 starting energy per level
    pub starting_energy: u32,
    /// +10 core HP per level
    pub core_hp: u32,
    /// +1 starting harvester per level
    pub starting_harvesters: u32,
    /// +1 starting drone per level
    pub starting_drones: u32,
    /// +5% unit damage per level
    pub unit_damage: u32,
    /// +5% unit HP per level
    pub unit_hp: u32,
    /// +5% resource gain per level
    pub resource_gain: u32,
}

impl MetaUpgrades {
    /// Get the cost for upgrading a specific stat
    pub fn upgrade_cost(&self, upgrade_type: MetaUpgradeType) -> u64 {
        let level = self.get_level(upgrade_type);
        // Cost scales: 10, 25, 50, 100, 200...
        match level {
            0 => 10,
            1 => 25,
            2 => 50,
            3 => 100,
            _ => 100 * (2_u64.pow(level - 3)),
        }
    }

    pub fn get_level(&self, upgrade_type: MetaUpgradeType) -> u32 {
        match upgrade_type {
            MetaUpgradeType::StartingMetal => self.starting_metal,
            MetaUpgradeType::StartingEnergy => self.starting_energy,
            MetaUpgradeType::CoreHP => self.core_hp,
            MetaUpgradeType::StartingHarvesters => self.starting_harvesters,
            MetaUpgradeType::StartingDrones => self.starting_drones,
            MetaUpgradeType::UnitDamage => self.unit_damage,
            MetaUpgradeType::UnitHP => self.unit_hp,
            MetaUpgradeType::ResourceGain => self.resource_gain,
        }
    }

    pub fn increment(&mut self, upgrade_type: MetaUpgradeType) {
        match upgrade_type {
            MetaUpgradeType::StartingMetal => self.starting_metal += 1,
            MetaUpgradeType::StartingEnergy => self.starting_energy += 1,
            MetaUpgradeType::CoreHP => self.core_hp += 1,
            MetaUpgradeType::StartingHarvesters => self.starting_harvesters += 1,
            MetaUpgradeType::StartingDrones => self.starting_drones += 1,
            MetaUpgradeType::UnitDamage => self.unit_damage += 1,
            MetaUpgradeType::UnitHP => self.unit_hp += 1,
            MetaUpgradeType::ResourceGain => self.resource_gain += 1,
        }
    }

    /// Get multiplicative bonus for unit damage (1.0 = no bonus)
    pub fn damage_multiplier(&self) -> f64 {
        1.0 + (self.unit_damage as f64 * 0.05)
    }

    /// Get multiplicative bonus for unit HP (1.0 = no bonus)
    pub fn hp_multiplier(&self) -> f64 {
        1.0 + (self.unit_hp as f64 * 0.05)
    }

    /// Get multiplicative bonus for resource gain (1.0 = no bonus)
    pub fn resource_multiplier(&self) -> f64 {
        1.0 + (self.resource_gain as f64 * 0.05)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaUpgradeType {
    StartingMetal,
    StartingEnergy,
    CoreHP,
    StartingHarvesters,
    StartingDrones,
    UnitDamage,
    UnitHP,
    ResourceGain,
}
