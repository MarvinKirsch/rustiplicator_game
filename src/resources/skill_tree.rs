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
    ResourceDropBonus,  // More resources from enemy kills
    DataBonus,          // More data from wave completion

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
    FirstStrikeBonus,   // Bonus damage on first hit

    // Special modifiers
    AssimilationChance,
    StealthDuration,
    SwarmBonus,
    CoreRegeneration,   // Core heals between waves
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

    skills.insert(
        "swarm_2".to_string(),
        Skill {
            id: "swarm_2".to_string(),
            name: "Hive Resilience".to_string(),
            description: "+15% unit health".to_string(),
            branch: SkillBranch::Swarm,
            tier: 2,
            prerequisites: vec!["swarm_1".to_string()],
            cost: SkillCost {
                data: 35.0,
                rare_elements: 5.0,
            },
            effects: vec![SkillEffect {
                modifier_type: ModifierType::UnitHealth,
                operation: ModifierOp::Multiply,
                value: 1.15,
            }],
        },
    );

    // Adaptation Branch
    skills.insert(
        "adapt_1".to_string(),
        Skill {
            id: "adapt_1".to_string(),
            name: "Reinforced Plating".to_string(),
            description: "+10% unit health".to_string(),
            branch: SkillBranch::Adaptation,
            tier: 1,
            prerequisites: vec![],
            cost: SkillCost {
                data: 12.0,
                rare_elements: 0.0,
            },
            effects: vec![SkillEffect {
                modifier_type: ModifierType::UnitHealth,
                operation: ModifierOp::Multiply,
                value: 1.10,
            }],
        },
    );

    skills.insert(
        "adapt_2".to_string(),
        Skill {
            id: "adapt_2".to_string(),
            name: "Combat Reflexes".to_string(),
            description: "+10% unit speed".to_string(),
            branch: SkillBranch::Adaptation,
            tier: 2,
            prerequisites: vec!["adapt_1".to_string()],
            cost: SkillCost {
                data: 28.0,
                rare_elements: 5.0,
            },
            effects: vec![SkillEffect {
                modifier_type: ModifierType::UnitSpeed,
                operation: ModifierOp::Multiply,
                value: 1.10,
            }],
        },
    );

    // Stealth Branch - First strike and evasion
    skills.insert(
        "stealth_1".to_string(),
        Skill {
            id: "stealth_1".to_string(),
            name: "Ambush Tactics".to_string(),
            description: "+15% unit damage".to_string(),
            branch: SkillBranch::Stealth,
            tier: 1,
            prerequisites: vec![],
            cost: SkillCost {
                data: 15.0,
                rare_elements: 0.0,
            },
            effects: vec![SkillEffect {
                modifier_type: ModifierType::UnitDamage,
                operation: ModifierOp::Multiply,
                value: 1.15,
            }],
        },
    );

    skills.insert(
        "stealth_2".to_string(),
        Skill {
            id: "stealth_2".to_string(),
            name: "Predator Instincts".to_string(),
            description: "+20% damage, +5% speed".to_string(),
            branch: SkillBranch::Stealth,
            tier: 2,
            prerequisites: vec!["stealth_1".to_string()],
            cost: SkillCost {
                data: 40.0,
                rare_elements: 10.0,
            },
            effects: vec![
                SkillEffect {
                    modifier_type: ModifierType::UnitDamage,
                    operation: ModifierOp::Multiply,
                    value: 1.20,
                },
                SkillEffect {
                    modifier_type: ModifierType::UnitSpeed,
                    operation: ModifierOp::Multiply,
                    value: 1.05,
                },
            ],
        },
    );

    // Assimilation Branch - Resource extraction and tech theft
    skills.insert(
        "assim_1".to_string(),
        Skill {
            id: "assim_1".to_string(),
            name: "Resource Extraction".to_string(),
            description: "+20% resource drops".to_string(),
            branch: SkillBranch::Assimilation,
            tier: 1,
            prerequisites: vec![],
            cost: SkillCost {
                data: 12.0,
                rare_elements: 0.0,
            },
            effects: vec![SkillEffect {
                modifier_type: ModifierType::ResourceDropBonus,
                operation: ModifierOp::Multiply,
                value: 1.20,
            }],
        },
    );

    skills.insert(
        "assim_2".to_string(),
        Skill {
            id: "assim_2".to_string(),
            name: "Tech Salvage".to_string(),
            description: "+30% data from waves".to_string(),
            branch: SkillBranch::Assimilation,
            tier: 2,
            prerequisites: vec!["assim_1".to_string()],
            cost: SkillCost {
                data: 30.0,
                rare_elements: 5.0,
            },
            effects: vec![SkillEffect {
                modifier_type: ModifierType::DataBonus,
                operation: ModifierOp::Multiply,
                value: 1.30,
            }],
        },
    );

    // Third tier skills for deeper progression
    skills.insert(
        "eff_3".to_string(),
        Skill {
            id: "eff_3".to_string(),
            name: "Core Regeneration".to_string(),
            description: "Core heals 5 HP per wave".to_string(),
            branch: SkillBranch::Efficiency,
            tier: 3,
            prerequisites: vec!["eff_2".to_string()],
            cost: SkillCost {
                data: 50.0,
                rare_elements: 15.0,
            },
            effects: vec![SkillEffect {
                modifier_type: ModifierType::CoreRegeneration,
                operation: ModifierOp::Add,
                value: 5.0,
            }],
        },
    );

    skills.insert(
        "rep_3".to_string(),
        Skill {
            id: "rep_3".to_string(),
            name: "Mass Production".to_string(),
            description: "Produce 3 units at once".to_string(),
            branch: SkillBranch::Replication,
            tier: 3,
            prerequisites: vec!["rep_2".to_string()],
            cost: SkillCost {
                data: 60.0,
                rare_elements: 20.0,
            },
            effects: vec![SkillEffect {
                modifier_type: ModifierType::BatchSize,
                operation: ModifierOp::Add,
                value: 1.0,  // +1 more (total 3 with rep_2)
            }],
        },
    );

    SkillTree {
        skills,
        unlocked: vec![],
    }
}
