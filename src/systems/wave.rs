use bevy::prelude::*;
use rand::Rng;
use std::f32::consts::PI;

use crate::components::UnitType;
use crate::resources::GameData;
use crate::systems::ReplicationQueue;

// Components
#[derive(Component)]
pub struct SwarmUnit {
    pub unit_type: UnitType,
    pub health: f32,
    pub damage: f32,
}

#[derive(Component)]
pub struct EnemyUnit {
    pub health: f32,
    pub damage: f32,
    pub reward_biomass: f64,
    pub reward_metal: f64,
    pub aggro: bool,
}

#[derive(Component)]
pub struct Velocity(pub Vec2);

#[derive(Component)]
pub struct HiveCore {
    pub health: f32,
    pub max_health: f32,
}

// Resources
#[derive(Resource, Default)]
pub struct WaveState {
    pub wave_number: u32,
    pub enemies_remaining: u32,
    pub enemies_to_spawn: u32,
    pub in_combat: bool,
    pub spawn_timer: f32,
}

pub struct WavePlugin;

impl Plugin for WavePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WaveState>()
            .add_systems(Startup, (spawn_core, spawn_initial_units))
            .add_systems(Update, (
                sync_built_units,
                spawn_enemies_circle,
                move_units,
                unit_behaviors,
                handle_combat,
                enemies_attack_core,
                check_wave_complete,
                check_game_over,
                handle_attack_input,
                handle_restart,
            ));
    }
}

fn spawn_core(mut commands: Commands) {
    // Central hive core
    commands.spawn((
        Sprite {
            color: Color::srgb(0.8, 0.4, 1.0),
            custom_size: Some(Vec2::new(40.0, 40.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -1.0),
        HiveCore { health: 100.0, max_health: 100.0 },
    ));
}

fn spawn_initial_units(mut commands: Commands, game_data: Res<GameData>) {
    let mut rng = rand::rng();

    for _ in 0..game_data.units.get(UnitType::Harvester) {
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Harvester);
    }
    for _ in 0..game_data.units.get(UnitType::Drone) {
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Drone);
    }
    for _ in 0..game_data.units.get(UnitType::Warrior) {
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Warrior);
    }
}

fn spawn_swarm_unit(commands: &mut Commands, rng: &mut impl Rng, unit_type: UnitType) {
    let (health, damage, color) = match unit_type {
        UnitType::Harvester => (20.0, 2.0, Color::srgb(0.2, 0.8, 0.2)),
        UnitType::Drone => (30.0, 5.0, Color::srgb(0.4, 0.4, 1.0)),
        UnitType::Warrior => (60.0, 12.0, Color::srgb(0.8, 0.2, 0.2)),
        _ => (25.0, 3.0, Color::srgb(0.6, 0.6, 0.6)),
    };

    // Spawn near center
    let angle = rng.random_range(0.0..PI * 2.0);
    let dist = rng.random_range(50.0..120.0);
    let x = angle.cos() * dist;
    let y = angle.sin() * dist;

    commands.spawn((
        Sprite {
            color,
            custom_size: Some(Vec2::new(10.0, 10.0)),
            ..default()
        },
        Transform::from_xyz(x, y, 0.0),
        SwarmUnit { unit_type, health, damage },
        Velocity(Vec2::ZERO),
    ));
}

// Spawn visual units when replication queue completes
fn sync_built_units(
    mut commands: Commands,
    _queue: Res<ReplicationQueue>,
    game_data: Res<GameData>,
    existing_units: Query<&SwarmUnit>,
) {
    // Only run if game_data changed
    if !game_data.is_changed() {
        return;
    }

    // Count existing visual units
    let mut harv = 0u32;
    let mut drone = 0u32;
    let mut warr = 0u32;
    for unit in &existing_units {
        match unit.unit_type {
            UnitType::Harvester => harv += 1,
            UnitType::Drone => drone += 1,
            UnitType::Warrior => warr += 1,
            _ => {}
        }
    }

    let mut rng = rand::rng();

    // Spawn missing units
    let need_harv = game_data.units.get(UnitType::Harvester).saturating_sub(harv);
    let need_drone = game_data.units.get(UnitType::Drone).saturating_sub(drone);
    let need_warr = game_data.units.get(UnitType::Warrior).saturating_sub(warr);

    for _ in 0..need_harv {
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Harvester);
    }
    for _ in 0..need_drone {
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Drone);
    }
    for _ in 0..need_warr {
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Warrior);
    }
}

fn spawn_enemies_circle(
    mut commands: Commands,
    mut wave: ResMut<WaveState>,
    time: Res<Time>,
) {
    if !wave.in_combat || wave.enemies_to_spawn == 0 {
        return;
    }

    wave.spawn_timer -= time.delta_secs();
    if wave.spawn_timer <= 0.0 {
        wave.spawn_timer = 0.5;

        // Spawn a small group (2-4 enemies)
        let mut rng = rand::rng();
        let group_size = rng.random_range(2..=4).min(wave.enemies_to_spawn);

        // Pick a random angle for this group
        let base_angle = rng.random_range(0.0..PI * 2.0);
        let spawn_radius = 350.0;

        for i in 0..group_size {
            let angle = base_angle + (i as f32 * 0.2); // Slight spread
            let x = angle.cos() * spawn_radius;
            let y = angle.sin() * spawn_radius;
            let health = 20.0 + wave.wave_number as f32 * 5.0;

            commands.spawn((
                Sprite {
                    color: Color::srgb(1.0, 0.3, 0.1),
                    custom_size: Some(Vec2::new(12.0, 12.0)),
                    ..default()
                },
                Transform::from_xyz(x, y, 0.0),
                EnemyUnit {
                    health,
                    damage: 3.0 + wave.wave_number as f32,
                    reward_biomass: 5.0,
                    reward_metal: 2.0,
                    aggro: false,
                },
                Velocity(Vec2::ZERO), // Start stationary
            ));

            wave.enemies_to_spawn -= 1;
            wave.enemies_remaining += 1;
        }
    }
}

fn move_units(
    mut swarm_query: Query<(&mut Transform, &Velocity), With<SwarmUnit>>,
    mut enemy_query: Query<(&mut Transform, &mut Velocity, &EnemyUnit), Without<SwarmUnit>>,
    time: Res<Time>,
) {
    // Move swarm units
    for (mut transform, velocity) in &mut swarm_query {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }

    // Move enemies (only if aggro'd, move toward center)
    for (mut transform, mut velocity, enemy) in &mut enemy_query {
        if enemy.aggro {
            let dir = -transform.translation.truncate().normalize_or_zero();
            velocity.0 = dir * 40.0;
        }
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}

fn handle_combat(
    mut commands: Commands,
    mut game_data: ResMut<GameData>,
    mut swarm_query: Query<(Entity, &Transform, &mut SwarmUnit), Without<EnemyUnit>>,
    mut enemy_query: Query<(Entity, &Transform, &mut EnemyUnit), Without<SwarmUnit>>,
) {
    for (swarm_entity, swarm_tf, mut swarm) in &mut swarm_query {
        for (enemy_entity, enemy_tf, mut enemy) in &mut enemy_query {
            let dist = swarm_tf.translation.distance(enemy_tf.translation);

            if dist < 40.0 {
                // Aggro on contact
                enemy.aggro = true;

                // Combat
                enemy.health -= swarm.damage * 0.1;
                swarm.health -= enemy.damage * 0.05;

                if enemy.health <= 0.0 {
                    game_data.resources.biomass += enemy.reward_biomass;
                    game_data.resources.metal += enemy.reward_metal;
                    game_data.stats.total_enemies_destroyed += 1;
                    commands.entity(enemy_entity).despawn();
                }

                if swarm.health <= 0.0 {
                    game_data.units.counts.entry(swarm.unit_type).and_modify(|c| *c = c.saturating_sub(1));
                    game_data.stats.total_units_lost += 1;
                    commands.entity(swarm_entity).despawn();
                }
                break;
            }
        }
    }
}

// Different behaviors per unit type
fn unit_behaviors(
    wave: Res<WaveState>,
    mut swarm_query: Query<(&Transform, &mut Velocity, &SwarmUnit)>,
    enemy_query: Query<(&Transform, &EnemyUnit)>,
) {
    for (transform, mut vel, unit) in &mut swarm_query {
        let pos = transform.translation.truncate();
        let dist_from_center = pos.length();

        match unit.unit_type {
            // Harvesters: Stay near base, never attack
            UnitType::Harvester => {
                if dist_from_center > 100.0 {
                    vel.0 = -pos.normalize_or_zero() * 25.0;
                } else if dist_from_center < 60.0 {
                    vel.0 = pos.normalize_or_zero() * 15.0;
                } else {
                    vel.0 = vel.0 * 0.9;
                }
            }
            // Drones: Chase nearest enemy when in combat
            UnitType::Drone => {
                if wave.in_combat {
                    if let Some((enemy_tf, _)) = enemy_query.iter()
                        .min_by(|a, b| {
                            let da = a.0.translation.distance(transform.translation);
                            let db = b.0.translation.distance(transform.translation);
                            da.partial_cmp(&db).unwrap()
                        })
                    {
                        let dir = (enemy_tf.translation.truncate() - pos).normalize_or_zero();
                        vel.0 = dir * 70.0;
                    }
                } else if dist_from_center > 120.0 {
                    vel.0 = -pos.normalize_or_zero() * 30.0;
                } else {
                    vel.0 = vel.0 * 0.95;
                }
            }
            // Warriors: Intercept enemies heading toward core
            UnitType::Warrior => {
                if wave.in_combat {
                    // Find enemy closest to core (most threatening)
                    if let Some((enemy_tf, _)) = enemy_query.iter()
                        .min_by(|a, b| {
                            let da = a.0.translation.length();
                            let db = b.0.translation.length();
                            da.partial_cmp(&db).unwrap()
                        })
                    {
                        let dir = (enemy_tf.translation.truncate() - pos).normalize_or_zero();
                        vel.0 = dir * 50.0; // Slower but tankier
                    }
                } else if dist_from_center > 80.0 {
                    vel.0 = -pos.normalize_or_zero() * 20.0;
                } else {
                    vel.0 = vel.0 * 0.9;
                }
            }
            _ => {
                vel.0 = vel.0 * 0.95;
            }
        }
    }
}

// Enemies that reach the core damage it
fn enemies_attack_core(
    mut commands: Commands,
    mut core_query: Query<(&Transform, &mut HiveCore)>,
    mut enemy_query: Query<(Entity, &Transform, &EnemyUnit)>,
) {
    let Ok((core_tf, mut core)) = core_query.single_mut() else { return };

    for (entity, enemy_tf, enemy) in &mut enemy_query {
        let dist = core_tf.translation.distance(enemy_tf.translation);
        if dist < 30.0 {
            // Enemy reached core - damage and despawn
            core.health -= enemy.damage * 2.0;
            commands.entity(entity).despawn();
        }
    }
}

fn check_wave_complete(
    mut wave: ResMut<WaveState>,
    mut game_data: ResMut<GameData>,
    enemies: Query<&EnemyUnit>,
) {
    if wave.in_combat && wave.enemies_to_spawn == 0 && enemies.is_empty() {
        wave.in_combat = false;
        wave.wave_number += 1;
        wave.enemies_remaining = 0;
        game_data.resources.data += 10.0 * wave.wave_number as f64;
    }
}

fn check_game_over(
    core_query: Query<&HiveCore>,
    mut next_state: ResMut<NextState<crate::game::GameState>>,
) {
    if let Ok(core) = core_query.single() {
        if core.health <= 0.0 {
            next_state.set(crate::game::GameState::GameOver);
        }
    }
}

fn handle_restart(
    keyboard: Res<ButtonInput<KeyCode>>,
    state: Res<State<crate::game::GameState>>,
    mut next_state: ResMut<NextState<crate::game::GameState>>,
    mut commands: Commands,
    mut wave: ResMut<WaveState>,
    mut game_data: ResMut<GameData>,
    all_units: Query<Entity, Or<(With<SwarmUnit>, With<EnemyUnit>, With<HiveCore>)>>,
) {
    if *state.get() == crate::game::GameState::GameOver && keyboard.just_pressed(KeyCode::KeyR) {
        // Despawn all game entities
        for entity in &all_units {
            commands.entity(entity).despawn();
        }

        // Reset state
        *wave = WaveState::default();
        *game_data = crate::resources::GameData::default();
        game_data.units.add(UnitType::Harvester, 5);
        game_data.units.add(UnitType::Drone, 3);

        // Respawn core and units will sync automatically
        commands.spawn((
            Sprite {
                color: Color::srgb(0.8, 0.4, 1.0),
                custom_size: Some(Vec2::new(40.0, 40.0)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, -1.0),
            HiveCore { health: 100.0, max_health: 100.0 },
        ));

        next_state.set(crate::game::GameState::Playing);
    }
}

fn handle_attack_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut wave: ResMut<WaveState>,
    mut swarm_query: Query<(&Transform, &mut Velocity), With<SwarmUnit>>,
    enemy_query: Query<&Transform, With<EnemyUnit>>,
) {
    if keyboard.just_pressed(KeyCode::Space) && !wave.in_combat {
        wave.in_combat = true;
        wave.enemies_to_spawn = 5 + wave.wave_number * 3;
        wave.enemies_remaining = 0;
        wave.spawn_timer = 0.0;
    }

    // Swarm units move toward nearest enemy
    if wave.in_combat {
        for (swarm_tf, mut vel) in &mut swarm_query {
            let mut nearest_dist = f32::MAX;
            let mut nearest_dir = Vec2::ZERO;

            for enemy_tf in &enemy_query {
                let diff = enemy_tf.translation.truncate() - swarm_tf.translation.truncate();
                let dist = diff.length();
                if dist < nearest_dist {
                    nearest_dist = dist;
                    nearest_dir = diff.normalize_or_zero();
                }
            }

            if nearest_dist < f32::MAX {
                vel.0 = nearest_dir * 60.0;
            } else {
                vel.0 = Vec2::ZERO;
            }
        }
    }
}
