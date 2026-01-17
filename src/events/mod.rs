#![allow(dead_code)]  // Placeholder events for future use

use bevy::prelude::*;

use crate::components::UnitType;

/// Event fired when a wave attack is launched
#[derive(Message, Debug, Clone)]
pub struct LaunchWaveEvent {
    pub target_id: u32,
    pub units: Vec<(UnitType, u32)>,
}

/// Event fired when combat resolves
#[derive(Message, Debug, Clone)]
pub struct CombatResolvedEvent {
    pub victory: bool,
    pub units_lost: u32,
    pub loot_biomass: f64,
    pub loot_metal: f64,
    pub loot_data: f64,
}

/// Event fired when a skill is unlocked
#[derive(Message, Debug, Clone)]
pub struct SkillUnlockedEvent {
    pub skill_id: String,
}

/// Event fired when resources change significantly
#[derive(Message, Debug, Clone)]
pub struct ResourceChangeEvent {
    pub biomass_delta: f64,
    pub metal_delta: f64,
    pub energy_delta: f64,
}

/// Event to request unit production
#[derive(Message, Debug, Clone)]
pub struct RequestReplicationEvent {
    pub unit_type: UnitType,
    pub count: u32,
}
