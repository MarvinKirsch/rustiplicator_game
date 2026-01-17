#![allow(dead_code)]  // Placeholder code for future use

use bevy::prelude::*;

use crate::components::UnitType;
use crate::resources::{GameData, ResourceCost, SkillTree, ModifierType};

/// Resource for tracking replication queue
#[derive(Resource, Default)]
pub struct ReplicationQueue {
    pub queue: Vec<ReplicationOrder>,
    pub current_progress: f32,
}

pub struct ReplicationOrder {
    pub unit_type: UnitType,
    pub count: u32,
}

/// System that handles unit replication over time
pub fn replication(
    mut game_data: ResMut<GameData>,
    queue: Option<ResMut<ReplicationQueue>>,
    skill_tree: Option<Res<SkillTree>>,
    time: Res<Time>,
) {
    // If no queue resource, skip (will be added when needed)
    let Some(mut queue) = queue else {
        return;
    };

    if queue.queue.is_empty() {
        return;
    }

    let delta = time.delta_secs();

    // Base replication time (seconds per unit)
    let base_time = 0.5;

    // Apply replication speed modifier from skill tree
    let speed_modifier = skill_tree
        .as_ref()
        .map(|st| st.get_modifier(ModifierType::ReplicationSpeed))
        .unwrap_or(1.0);

    // Faster replication with higher speed modifier
    queue.current_progress += delta * speed_modifier as f32;

    // Check if unit is complete
    if queue.current_progress >= base_time {
        if let Some(order) = queue.queue.first_mut() {
            // Get batch size modifier (base 1, can be increased by skills)
            let batch_modifier = skill_tree
                .as_ref()
                .map(|st| st.get_modifier(ModifierType::BatchSize))
                .unwrap_or(1.0);
            let batch_size = (batch_modifier as u32).max(1).min(order.count);

            // Complete batch_size units at once
            game_data.units.add(order.unit_type, batch_size);
            game_data.stats.total_units_produced += batch_size as u64;

            order.count = order.count.saturating_sub(batch_size);
            if order.count == 0 {
                queue.queue.remove(0);
            }

            queue.current_progress = 0.0;
        }
    }
}

/// Helper to queue a unit for replication (called from UI)
pub fn queue_replication(
    game_data: &mut GameData,
    queue: &mut ReplicationQueue,
    unit_type: UnitType,
    count: u32,
) -> bool {
    let stats = unit_type.base_stats();
    let cost = ResourceCost::new()
        .biomass(stats.replication_cost as f64 * count as f64)
        .metal(stats.replication_cost as f64 * 0.5 * count as f64);

    if game_data.resources.spend(&cost) {
        queue.queue.push(ReplicationOrder { unit_type, count });
        true
    } else {
        false
    }
}
