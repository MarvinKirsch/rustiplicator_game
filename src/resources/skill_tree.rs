#![allow(dead_code)]  // Placeholder code for future use

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Skill tree resource
#[derive(Resource, Debug, Clone, Default, Serialize, Deserialize)]
pub struct SkillTree {
    pub skills: HashMap<String, Skill>,
    pub unlocked: Vec<String>,
}

impl SkillTree {
    pub fn is_unlocked(&self, skill_id: &str) -> bool {
        self.unlocked.contains(&skill_id.to_string())
    }

    pub fn can_unlock(&self, skill_id: &str) -> bool {
        if let Some(skill) = self.skills.get(skill_id) {
            // Check prerequisites
            skill.prerequisites.iter().all(|prereq| self.is_unlocked(prereq))
        } else {
            false
        }
    }

    pub fn unlock(&mut self, skill_id: &str) -> bool {
        if self.can_unlock(skill_id) && !self.is_unlocked(skill_id) {
            self.unlocked.push(skill_id.to_string());
            true
        } else {
            false
        }
    }

    pub fn get_modifier(&self, modifier_type: ModifierType) -> f64 {
        let mut total = 1.0;
        for skill_id in &self.unlocked {
            if let Some(skill) = self.skills.get(skill_id) {
                for effect in &skill.effects {
                    if effect.modifier_type == modifier_type {
                        match effect.operation {
                            ModifierOp::Add => total += effect.value,
                            ModifierOp::Multiply => total *= effect.value,
                        }
                    }
                }
            }
        }
        total
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub description: String,
    pub branch: SkillBranch,
    pub tier: u32,
    pub prerequisites: Vec<String>,
    pub cost: SkillCost,
    pub effects: Vec<SkillEffect>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SkillBranch {
    Efficiency,
    Replication,
    Adaptation,
    Swarm,
    Assimilation,
    Stealth,
    Ascension,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SkillCost {
    pub data: f64,
    pub rare_elements: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillEffect {
    pub modifier_type: ModifierType,
    pub operation: ModifierOp,
    pub value: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModifierType {
    // Resource modifiers
    BiomassGain,
    MetalGain,
    EnergyGain,
    HarvestSpeed,

    // Replication modifiers
    ReplicationSpeed,
    ReplicationCost,
    BatchSize,

    // Combat modifiers
    UnitDamage,
    UnitHealth,
    UnitSpeed,
    CritChance,
    CritDamage,

    // Special modifiers
    AssimilationChance,
    StealthDuration,
    SwarmBonus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModifierOp {
    Add,
    Multiply,
}

/// Create the default skill tree
pub fn create_default_skill_tree() -> SkillTree {
    let mut skills = HashMap::new();

    // Efficiency Branch
    skills.insert(
        "eff_1".to_string(),
        Skill {
            id: "eff_1".to_string(),
            name: "Efficient Harvesting".to_string(),
            description: "Increase resource gathering by 25%".to_string(),
            branch: SkillBranch::Efficiency,
            tier: 1,
            prerequisites: vec![],
            cost: SkillCost {
                data: 10.0,
                rare_elements: 0.0,
            },
            effects: vec![SkillEffect {
                modifier_type: ModifierType::HarvestSpeed,
                operation: ModifierOp::Multiply,
                value: 1.25,
            }],
        },
    );

    skills.insert(
        "eff_2".to_string(),
        Skill {
            id: "eff_2".to_string(),
            name: "Optimized Conversion".to_string(),
            description: "Reduce replication costs by 15%".to_string(),
            branch: SkillBranch::Efficiency,
            tier: 2,
            prerequisites: vec!["eff_1".to_string()],
            cost: SkillCost {
                data: 25.0,
                rare_elements: 5.0,
            },
            effects: vec![SkillEffect {
                modifier_type: ModifierType::ReplicationCost,
                operation: ModifierOp::Multiply,
                value: 0.85,
            }],
        },
    );

    // Replication Branch
    skills.insert(
        "rep_1".to_string(),
        Skill {
            id: "rep_1".to_string(),
            name: "Rapid Assembly".to_string(),
            description: "Increase replication speed by 20%".to_string(),
            branch: SkillBranch::Replication,
            tier: 1,
            prerequisites: vec![],
            cost: SkillCost {
                data: 10.0,
                rare_elements: 0.0,
            },
            effects: vec![SkillEffect {
                modifier_type: ModifierType::ReplicationSpeed,
                operation: ModifierOp::Multiply,
                value: 1.2,
            }],
        },
    );

    skills.insert(
        "rep_2".to_string(),
        Skill {
            id: "rep_2".to_string(),
            name: "Batch Production".to_string(),
            description: "Produce 2 units at a time".to_string(),
            branch: SkillBranch::Replication,
            tier: 2,
            prerequisites: vec!["rep_1".to_string()],
            cost: SkillCost {
                data: 30.0,
                rare_elements: 10.0,
            },
            effects: vec![SkillEffect {
                modifier_type: ModifierType::BatchSize,
                operation: ModifierOp::Add,
                value: 1.0,
            }],
        },
    );

    // Swarm Branch
    skills.insert(
        "swarm_1".to_string(),
        Skill {
            id: "swarm_1".to_string(),
            name: "Strength in Numbers".to_string(),
            description: "+1% damage per 10 units".to_string(),
            branch: SkillBranch::Swarm,
            tier: 1,
            prerequisites: vec![],
            cost: SkillCost {
                data: 15.0,
                rare_elements: 0.0,
            },
            effects: vec![SkillEffect {
                modifier_type: ModifierType::SwarmBonus,
                operation: ModifierOp::Add,
                value: 0.01,
            }],
        },
    );

    SkillTree {
        skills,
        unlocked: vec![],
    }
}
