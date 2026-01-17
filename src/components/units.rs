#![allow(dead_code)]  // Placeholder code for future use

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Marker for all replicator units
#[derive(Component, Debug, Clone)]
pub struct Replicator;

/// Unit type classification
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UnitType {
    // Tier 1
    Harvester,
    Scout,
    Drone,
    // Tier 2
    Warrior,
    Infiltrator,
    Builder,
    Converter,  // Converts biomass to metal
    Guardian,   // Defensive unit, protects harvesters
    // Tier 3
    Assimilator,
    SwarmLord,
    SiegeForm,
    // Core
    ReplicationNode,
    HiveCore,
}

impl UnitType {
    pub fn base_stats(&self) -> UnitStats {
        match self {
            UnitType::Harvester => UnitStats {
                health: 10.0,
                damage: 0.0,
                speed: 1.0,
                harvest_rate: 5.0,
                replication_cost: 10.0,
            },
            UnitType::Scout => UnitStats {
                health: 5.0,
                damage: 1.0,
                speed: 3.0,
                harvest_rate: 0.0,
                replication_cost: 8.0,
            },
            UnitType::Drone => UnitStats {
                health: 15.0,
                damage: 5.0,
                speed: 2.0,
                harvest_rate: 0.0,
                replication_cost: 15.0,
            },
            UnitType::Warrior => UnitStats {
                health: 50.0,
                damage: 15.0,
                speed: 1.5,
                harvest_rate: 0.0,
                replication_cost: 40.0,
            },
            UnitType::Infiltrator => UnitStats {
                health: 8.0,
                damage: 3.0,
                speed: 2.5,
                harvest_rate: 0.0,
                replication_cost: 35.0,
            },
            UnitType::Builder => UnitStats {
                health: 20.0,
                damage: 0.0,
                speed: 1.0,
                harvest_rate: 0.0,
                replication_cost: 25.0,
            },
            UnitType::Converter => UnitStats {
                health: 25.0,
                damage: 0.0,
                speed: 0.5,  // Slow, stays near core
                harvest_rate: 0.0,
                replication_cost: 30.0,
            },
            UnitType::Guardian => UnitStats {
                health: 70.0,
                damage: 8.0,
                speed: 1.2,
                harvest_rate: 0.0,
                replication_cost: 35.0,
            },
            UnitType::Assimilator => UnitStats {
                health: 30.0,
                damage: 8.0,
                speed: 1.5,
                harvest_rate: 0.0,
                replication_cost: 60.0,
            },
            UnitType::SwarmLord => UnitStats {
                health: 40.0,
                damage: 5.0,
                speed: 1.0,
                harvest_rate: 0.0,
                replication_cost: 80.0,
            },
            UnitType::SiegeForm => UnitStats {
                health: 60.0,
                damage: 30.0,
                speed: 0.5,
                harvest_rate: 0.0,
                replication_cost: 100.0,
            },
            UnitType::ReplicationNode => UnitStats {
                health: 100.0,
                damage: 0.0,
                speed: 0.0,
                harvest_rate: 0.0,
                replication_cost: 200.0,
            },
            UnitType::HiveCore => UnitStats {
                health: 500.0,
                damage: 0.0,
                speed: 0.0,
                harvest_rate: 0.0,
                replication_cost: 0.0, // Cannot be replicated
            },
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct UnitStats {
    pub health: f32,
    pub damage: f32,
    pub speed: f32,
    pub harvest_rate: f32,
    pub replication_cost: f32,
}

/// Current health of a unit
#[derive(Component, Debug, Clone)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

impl Health {
    pub fn new(max: f32) -> Self {
        Self { current: max, max }
    }

    pub fn is_alive(&self) -> bool {
        self.current > 0.0
    }

    pub fn take_damage(&mut self, amount: f32) {
        self.current = (self.current - amount).max(0.0);
    }

    pub fn heal(&mut self, amount: f32) {
        self.current = (self.current + amount).min(self.max);
    }
}

/// Movement speed component
#[derive(Component, Debug, Clone)]
pub struct Speed(pub f32);

/// Damage dealt in combat
#[derive(Component, Debug, Clone)]
pub struct Damage(pub f32);

/// Resource harvesting capability
#[derive(Component, Debug, Clone)]
pub struct HarvestRate(pub f32);
