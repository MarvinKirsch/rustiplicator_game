#![allow(dead_code)]  // Placeholder combat system for future use

use bevy::prelude::*;

use crate::components::{Damage, Enemy, Health, InCombat, Replicator, Target};

/// System that processes combat between units
pub fn process_combat(
    mut commands: Commands,
    mut replicators: Query<(Entity, &Damage, &Target), (With<Replicator>, With<InCombat>)>,
    mut enemies: Query<(Entity, &mut Health), With<Enemy>>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();

    for (attacker_entity, damage, target) in replicators.iter_mut() {
        if let Ok((enemy_entity, mut enemy_health)) = enemies.get_mut(target.0) {
            // Apply damage (DPS model)
            enemy_health.take_damage(damage.0 * delta);

            if !enemy_health.is_alive() {
                // Enemy defeated
                commands.entity(enemy_entity).despawn();
                commands.entity(attacker_entity).remove::<InCombat>();
                commands.entity(attacker_entity).remove::<Target>();
            }
        } else {
            // Target no longer exists
            commands.entity(attacker_entity).remove::<InCombat>();
            commands.entity(attacker_entity).remove::<Target>();
        }
    }
}

/// System that handles enemy attacks against replicators
pub fn enemy_combat(
    mut commands: Commands,
    mut enemies: Query<(Entity, &Damage, &Target), (With<Enemy>, With<InCombat>)>,
    mut replicators: Query<(Entity, &mut Health), With<Replicator>>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();

    for (_enemy_entity, damage, target) in enemies.iter_mut() {
        if let Ok((replicator_entity, mut replicator_health)) = replicators.get_mut(target.0) {
            replicator_health.take_damage(damage.0 * delta);

            if !replicator_health.is_alive() {
                commands.entity(replicator_entity).despawn();
            }
        }
    }
}
