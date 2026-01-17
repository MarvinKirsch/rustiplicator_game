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
    pub max_health: f32,
    pub damage: f32,
    pub swarm_group: u8,  // 0-3, units only flock with same group
}

// Resource for tracking swarm group assignment
#[derive(Resource, Default)]
pub struct SwarmGroupCounter(pub u8);

const NUM_SWARM_GROUPS: u8 = 4;

// Health bar marker
#[derive(Component)]
pub struct HealthBar;

#[derive(Component, Clone, Copy, PartialEq)]
pub enum EnemyType {
    Basic,  // Standard enemy
    Scout,  // Fast, weak
    Tank,   // Slow, tanky
    Swarm,  // Many, very weak
}

#[derive(Component)]
pub struct EnemyUnit {
    pub enemy_type: EnemyType,
    pub health: f32,
    pub max_health: f32,
    pub damage: f32,
    pub speed: f32,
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

// Tank projectile
#[derive(Component)]
pub struct EnemyProjectile {
    pub damage: f32,
    pub lifetime: f32,
}

// Timer for tank shooting
#[derive(Component)]
pub struct ShootTimer(pub f32);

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
            .init_resource::<SwarmGroupCounter>()
            .add_systems(Startup, (spawn_core, spawn_initial_units))
            .add_systems(Update, (
                sync_built_units,
                spawn_enemies_circle,
                enemy_behaviors,
                enemy_separation,
                tank_shooting,
                update_projectiles,
                move_units,
                unit_behaviors,
                handle_combat,
                projectile_hits,
                enemies_attack_core,
                update_health_bars,
                check_wave_complete,
                check_game_over,
                handle_attack_input,
                handle_restart,
            ));
    }
}

// Core health bar marker
#[derive(Component)]
pub struct CoreHealthBar;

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
    )).with_children(|parent| {
        // Core health bar background
        parent.spawn((
            Sprite {
                color: Color::srgb(0.2, 0.2, 0.2),
                custom_size: Some(Vec2::new(50.0, 4.0)),
                ..default()
            },
            Transform::from_xyz(0.0, 30.0, 0.1),
        ));
        // Core health bar foreground
        parent.spawn((
            Sprite {
                color: Color::srgb(0.8, 0.4, 1.0),
                custom_size: Some(Vec2::new(50.0, 4.0)),
                ..default()
            },
            Transform::from_xyz(0.0, 30.0, 0.2),
            CoreHealthBar,
        ));
    });
}

fn spawn_initial_units(mut commands: Commands, game_data: Res<GameData>, mut group_counter: ResMut<SwarmGroupCounter>) {
    let mut rng = rand::rng();

    for _ in 0..game_data.units.get(UnitType::Harvester) {
        let group = group_counter.0 % NUM_SWARM_GROUPS;
        group_counter.0 = group_counter.0.wrapping_add(1);
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Harvester, group);
    }
    for _ in 0..game_data.units.get(UnitType::Drone) {
        let group = group_counter.0 % NUM_SWARM_GROUPS;
        group_counter.0 = group_counter.0.wrapping_add(1);
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Drone, group);
    }
    for _ in 0..game_data.units.get(UnitType::Warrior) {
        let group = group_counter.0 % NUM_SWARM_GROUPS;
        group_counter.0 = group_counter.0.wrapping_add(1);
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Warrior, group);
    }
}

fn spawn_swarm_unit(commands: &mut Commands, rng: &mut impl Rng, unit_type: UnitType, swarm_group: u8) {
    let (health, damage, color) = match unit_type {
        UnitType::Harvester => (20.0, 2.0, Color::srgb(0.2, 0.8, 0.2)),  // Green
        UnitType::Drone => (30.0, 5.0, Color::srgb(0.4, 0.4, 1.0)),       // Blue
        UnitType::Warrior => (60.0, 12.0, Color::srgb(0.8, 0.2, 0.2)),    // Red
        UnitType::Converter => (25.0, 0.0, Color::srgb(0.9, 0.6, 0.1)),   // Orange-gold
        _ => (25.0, 3.0, Color::srgb(0.6, 0.6, 0.6)),
    };

    // Spawn near center, with group-based offset
    let group_offset = swarm_group as f32 * PI / 2.0;  // Each group starts at different angle
    let angle = rng.random_range(0.0..PI * 0.4) + group_offset;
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
        SwarmUnit { unit_type, health, max_health: health, damage, swarm_group },
        Velocity(Vec2::ZERO),
    )).with_children(|parent| {
        // Health bar background (dark)
        parent.spawn((
            Sprite {
                color: Color::srgb(0.2, 0.2, 0.2),
                custom_size: Some(Vec2::new(12.0, 2.0)),
                ..default()
            },
            Transform::from_xyz(0.0, 8.0, 0.1),
        ));
        // Health bar foreground (green)
        parent.spawn((
            Sprite {
                color: Color::srgb(0.2, 1.0, 0.2),
                custom_size: Some(Vec2::new(12.0, 2.0)),
                ..default()
            },
            Transform::from_xyz(0.0, 8.0, 0.2),
            HealthBar,
        ));
    });
}

// Spawn visual units when replication queue completes
fn sync_built_units(
    mut commands: Commands,
    _queue: Res<ReplicationQueue>,
    game_data: Res<GameData>,
    existing_units: Query<&SwarmUnit>,
    mut group_counter: ResMut<SwarmGroupCounter>,
) {
    // Only run if game_data changed
    if !game_data.is_changed() {
        return;
    }

    // Count existing visual units
    let mut harv = 0u32;
    let mut drone = 0u32;
    let mut warr = 0u32;
    let mut conv = 0u32;
    for unit in &existing_units {
        match unit.unit_type {
            UnitType::Harvester => harv += 1,
            UnitType::Drone => drone += 1,
            UnitType::Warrior => warr += 1,
            UnitType::Converter => conv += 1,
            _ => {}
        }
    }

    let mut rng = rand::rng();

    // Spawn missing units
    let need_harv = game_data.units.get(UnitType::Harvester).saturating_sub(harv);
    let need_drone = game_data.units.get(UnitType::Drone).saturating_sub(drone);
    let need_warr = game_data.units.get(UnitType::Warrior).saturating_sub(warr);
    let need_conv = game_data.units.get(UnitType::Converter).saturating_sub(conv);

    for _ in 0..need_harv {
        let group = group_counter.0 % NUM_SWARM_GROUPS;
        group_counter.0 = group_counter.0.wrapping_add(1);
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Harvester, group);
    }
    for _ in 0..need_drone {
        let group = group_counter.0 % NUM_SWARM_GROUPS;
        group_counter.0 = group_counter.0.wrapping_add(1);
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Drone, group);
    }
    for _ in 0..need_warr {
        let group = group_counter.0 % NUM_SWARM_GROUPS;
        group_counter.0 = group_counter.0.wrapping_add(1);
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Warrior, group);
    }
    for _ in 0..need_conv {
        let group = group_counter.0 % NUM_SWARM_GROUPS;
        group_counter.0 = group_counter.0.wrapping_add(1);
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Converter, group);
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
        wave.spawn_timer = 0.4;

        let mut rng = rand::rng();

        // Pick enemy type based on wave number and randomness
        let enemy_type = pick_enemy_type(&mut rng, wave.wave_number);

        // Group size varies by enemy type
        let group_size = match enemy_type {
            EnemyType::Swarm => rng.random_range(4..=8).min(wave.enemies_to_spawn),
            EnemyType::Tank => 1.min(wave.enemies_to_spawn),
            _ => rng.random_range(2..=4).min(wave.enemies_to_spawn),
        };

        let base_angle = rng.random_range(0.0..PI * 2.0);
        let spawn_radius = 350.0;

        for i in 0..group_size {
            let angle = base_angle + (i as f32 * 0.15);
            let x = angle.cos() * spawn_radius;
            let y = angle.sin() * spawn_radius;

            spawn_enemy(&mut commands, x, y, enemy_type, wave.wave_number);
            wave.enemies_to_spawn -= 1;
            wave.enemies_remaining += 1;
        }
    }
}

fn pick_enemy_type(rng: &mut impl Rng, wave_number: u32) -> EnemyType {
    let roll: f32 = rng.random();

    // Later waves get harder enemy types
    if wave_number < 2 {
        EnemyType::Basic
    } else if wave_number < 4 {
        if roll < 0.7 { EnemyType::Basic }
        else { EnemyType::Scout }
    } else if wave_number < 6 {
        if roll < 0.5 { EnemyType::Basic }
        else if roll < 0.75 { EnemyType::Scout }
        else { EnemyType::Swarm }
    } else {
        if roll < 0.3 { EnemyType::Basic }
        else if roll < 0.5 { EnemyType::Scout }
        else if roll < 0.7 { EnemyType::Swarm }
        else { EnemyType::Tank }
    }
}

fn spawn_enemy(commands: &mut Commands, x: f32, y: f32, enemy_type: EnemyType, wave_number: u32) {
    let wave_scale = 1.0 + wave_number as f32 * 0.15;

    let (health, damage, speed, size, color, biomass, metal) = match enemy_type {
        EnemyType::Basic => (
            20.0 * wave_scale,
            3.0 * wave_scale,
            40.0,
            12.0,
            Color::srgb(1.0, 0.4, 0.1),  // Orange
            5.0, 2.0
        ),
        EnemyType::Scout => (
            10.0 * wave_scale,
            2.0 * wave_scale,
            80.0,
            8.0,
            Color::srgb(1.0, 1.0, 0.2),  // Yellow
            3.0, 1.0
        ),
        EnemyType::Tank => (
            80.0 * wave_scale,
            12.0 * wave_scale,  // Higher projectile damage
            15.0,  // Even slower
            22.0,
            Color::srgb(0.6, 0.1, 0.1),  // Dark red
            15.0, 10.0
        ),
        EnemyType::Swarm => (
            8.0 * wave_scale,
            1.5 * wave_scale,
            55.0,
            6.0,
            Color::srgb(1.0, 0.5, 0.8),  // Pink
            2.0, 0.5
        ),
    };

    let mut entity = commands.spawn((
        Sprite {
            color,
            custom_size: Some(Vec2::new(size, size)),
            ..default()
        },
        Transform::from_xyz(x, y, 0.0),
        EnemyUnit {
            enemy_type,
            health,
            max_health: health,
            damage,
            speed,
            reward_biomass: biomass,
            reward_metal: metal,
            aggro: false,
        },
        Velocity(Vec2::ZERO),
    ));

    // Add health bar
    entity.with_children(|parent| {
        // Health bar background (dark)
        parent.spawn((
            Sprite {
                color: Color::srgb(0.2, 0.2, 0.2),
                custom_size: Some(Vec2::new(14.0, 2.0)),
                ..default()
            },
            Transform::from_xyz(0.0, size / 2.0 + 4.0, 0.1),
        ));
        // Health bar foreground
        parent.spawn((
            Sprite {
                color: Color::srgb(1.0, 0.3, 0.1),
                custom_size: Some(Vec2::new(14.0, 2.0)),
                ..default()
            },
            Transform::from_xyz(0.0, size / 2.0 + 4.0, 0.2),
            HealthBar,
        ));
    });

    // Add shoot timer for tanks
    if enemy_type == EnemyType::Tank {
        entity.insert(ShootTimer(2.0));
    }
}

fn move_units(
    mut swarm_query: Query<(&mut Transform, &Velocity), (With<SwarmUnit>, Without<EnemyUnit>, Without<EnemyProjectile>)>,
    mut enemy_query: Query<(&mut Transform, &Velocity, &EnemyUnit), Without<EnemyProjectile>>,
    mut proj_query: Query<(&mut Transform, &Velocity), With<EnemyProjectile>>,
    time: Res<Time>,
) {
    // Move swarm units
    for (mut transform, velocity) in &mut swarm_query {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }

    // Move enemies (velocity is set by enemy_behaviors)
    for (mut transform, velocity, _) in &mut enemy_query {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }

    // Move projectiles
    for (mut transform, velocity) in &mut proj_query {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}

// Enemy AI behaviors - simple movement toward core
fn enemy_behaviors(
    wave: Res<WaveState>,
    mut enemy_query: Query<(&Transform, &mut Velocity, &EnemyUnit)>,
    swarm_query: Query<&Transform, With<SwarmUnit>>,
) {
    if !wave.in_combat {
        return;
    }

    for (transform, mut velocity, enemy) in &mut enemy_query {
        let pos = transform.translation.truncate();
        let dist_to_core = pos.length();
        let to_core = -pos.normalize_or_zero();

        // Boundary force - push back if too far from center
        let max_dist = 400.0;
        let boundary_force = if dist_to_core > max_dist {
            to_core * (dist_to_core - max_dist) * 0.1
        } else {
            Vec2::ZERO
        };

        match enemy.enemy_type {
            EnemyType::Basic | EnemyType::Swarm | EnemyType::Tank => {
                // Simple: head directly to core
                velocity.0 = to_core * enemy.speed + boundary_force;
            }

            EnemyType::Scout => {
                // Fast, avoids player swarm units while heading to core
                let mut avoidance = Vec2::ZERO;
                for swarm_tf in &swarm_query {
                    let diff = pos - swarm_tf.translation.truncate();
                    let dist = diff.length();
                    if dist < 60.0 && dist > 0.1 {
                        avoidance += diff.normalize() * (60.0 - dist) / 60.0;
                    }
                }

                let core_pull = to_core * 1.5;
                let avoidance_clamped = avoidance.clamp_length_max(1.0);
                let combined = (core_pull + avoidance_clamped).normalize_or_zero();
                velocity.0 = combined * enemy.speed + boundary_force;
            }
        }
    }
}

// Prevent enemies from overlapping
fn enemy_separation(
    mut query: Query<(Entity, &Transform, &mut Velocity, &EnemyUnit)>,
) {
    let positions: Vec<(Entity, Vec2, EnemyType)> = query
        .iter()
        .map(|(e, t, _, u)| (e, t.translation.truncate(), u.enemy_type))
        .collect();

    for (entity, transform, mut velocity, enemy) in &mut query {
        let pos = transform.translation.truncate();
        let mut push = Vec2::ZERO;

        let min_dist = match enemy.enemy_type {
            EnemyType::Tank => 30.0,
            EnemyType::Swarm => 12.0,  // Already handled by boid separation
            _ => 20.0,
        };

        for &(other_entity, other_pos, _) in &positions {
            if entity == other_entity { continue; }
            let diff = pos - other_pos;
            let dist = diff.length();

            if dist < min_dist && dist > 0.1 {
                push += diff.normalize() * (min_dist - dist) * 0.5;
            }
        }

        velocity.0 += push;
    }
}

// Tanks shoot projectiles at nearest swarm unit
fn tank_shooting(
    mut commands: Commands,
    time: Res<Time>,
    wave: Res<WaveState>,
    mut tanks: Query<(&Transform, &EnemyUnit, &mut ShootTimer)>,
    swarm_query: Query<&Transform, With<SwarmUnit>>,
) {
    if !wave.in_combat {
        return;
    }

    for (tank_tf, enemy, mut timer) in &mut tanks {
        timer.0 -= time.delta_secs();

        if timer.0 <= 0.0 {
            timer.0 = 2.5; // Reset timer

            // Find nearest swarm unit to shoot at
            let tank_pos = tank_tf.translation.truncate();
            if let Some(target_tf) = swarm_query.iter()
                .min_by(|a, b| {
                    let da = a.translation.truncate().distance(tank_pos);
                    let db = b.translation.truncate().distance(tank_pos);
                    da.partial_cmp(&db).unwrap()
                })
            {
                let target_pos = target_tf.translation.truncate();
                let dir = (target_pos - tank_pos).normalize_or_zero();

                // Spawn projectile
                commands.spawn((
                    Sprite {
                        color: Color::srgb(1.0, 0.2, 0.0),
                        custom_size: Some(Vec2::new(6.0, 6.0)),
                        ..default()
                    },
                    Transform::from_xyz(tank_pos.x, tank_pos.y, 0.5),
                    EnemyProjectile {
                        damage: enemy.damage,
                        lifetime: 3.0,
                    },
                    Velocity(dir * 150.0),
                ));
            }
        }
    }
}

// Update projectile lifetime
fn update_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut EnemyProjectile)>,
) {
    for (entity, mut proj) in &mut query {
        proj.lifetime -= time.delta_secs();
        if proj.lifetime <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

// Projectiles damage swarm units
fn projectile_hits(
    mut commands: Commands,
    mut game_data: ResMut<GameData>,
    proj_query: Query<(Entity, &Transform, &EnemyProjectile)>,
    mut swarm_query: Query<(Entity, &Transform, &mut SwarmUnit)>,
) {
    use std::collections::HashSet;
    let mut dead_projs: HashSet<Entity> = HashSet::new();
    let mut dead_swarm: HashSet<Entity> = HashSet::new();

    for (proj_entity, proj_tf, proj) in &proj_query {
        if dead_projs.contains(&proj_entity) { continue; }

        for (swarm_entity, swarm_tf, mut swarm) in &mut swarm_query {
            if dead_swarm.contains(&swarm_entity) { continue; }

            let dist = proj_tf.translation.distance(swarm_tf.translation);
            if dist < 15.0 {
                // Hit!
                swarm.health -= proj.damage;
                dead_projs.insert(proj_entity);

                if swarm.health <= 0.0 {
                    game_data.units.counts.entry(swarm.unit_type).and_modify(|c| *c = c.saturating_sub(1));
                    game_data.stats.total_units_lost += 1;
                    dead_swarm.insert(swarm_entity);
                }
                break;
            }
        }
    }

    for entity in dead_projs {
        commands.entity(entity).despawn();
    }
    for entity in dead_swarm {
        commands.entity(entity).despawn();
    }
}

fn handle_combat(
    mut commands: Commands,
    mut game_data: ResMut<GameData>,
    mut swarm_query: Query<(Entity, &Transform, &mut SwarmUnit), Without<EnemyUnit>>,
    mut enemy_query: Query<(Entity, &Transform, &mut EnemyUnit), Without<SwarmUnit>>,
) {
    use std::collections::HashSet;
    let mut dead_enemies: HashSet<Entity> = HashSet::new();
    let mut dead_swarm: HashSet<Entity> = HashSet::new();

    for (swarm_entity, swarm_tf, mut swarm) in &mut swarm_query {
        if dead_swarm.contains(&swarm_entity) { continue; }

        for (enemy_entity, enemy_tf, mut enemy) in &mut enemy_query {
            if dead_enemies.contains(&enemy_entity) { continue; }

            let dist = swarm_tf.translation.distance(enemy_tf.translation);

            if dist < 40.0 {
                // Aggro on contact
                enemy.aggro = true;

                // Combat
                enemy.health -= swarm.damage * 0.1;
                swarm.health -= enemy.damage * 0.05;

                if enemy.health <= 0.0 && !dead_enemies.contains(&enemy_entity) {
                    game_data.resources.biomass += enemy.reward_biomass;
                    game_data.resources.metal += enemy.reward_metal;
                    game_data.stats.total_enemies_destroyed += 1;
                    dead_enemies.insert(enemy_entity);
                }

                if swarm.health <= 0.0 && !dead_swarm.contains(&swarm_entity) {
                    game_data.units.counts.entry(swarm.unit_type).and_modify(|c| *c = c.saturating_sub(1));
                    game_data.stats.total_units_lost += 1;
                    dead_swarm.insert(swarm_entity);
                }
                break;
            }
        }
    }

    // Despawn all dead entities
    for entity in dead_enemies {
        commands.entity(entity).despawn();
    }
    for entity in dead_swarm {
        commands.entity(entity).despawn();
    }
}

// Player swarm unit behaviors with boid-like flocking
fn unit_behaviors(
    time: Res<Time>,
    wave: Res<WaveState>,
    mut swarm_query: Query<(Entity, &Transform, &mut Velocity, &SwarmUnit)>,
    enemy_query: Query<(&Transform, &EnemyUnit)>,
) {
    // Collect all swarm unit data for boid calculations
    let units: Vec<(Entity, Vec2, Vec2, UnitType, u8)> = swarm_query
        .iter()
        .map(|(e, t, v, u)| (e, t.translation.truncate(), v.0, u.unit_type, u.swarm_group))
        .collect();

    for (entity, transform, mut vel, unit) in &mut swarm_query {
        let pos = transform.translation.truncate();
        let dist_from_center = pos.length();

        // Calculate boid forces with nearby units of same type AND same group
        let mut cohesion = Vec2::ZERO;
        let mut separation = Vec2::ZERO;
        let mut alignment = Vec2::ZERO;
        let mut neighbors = 0;

        let boid_radius = 80.0;
        let separation_radius = 25.0;

        for &(other_entity, other_pos, other_vel, other_type, other_group) in &units {
            if entity == other_entity { continue; }
            // Only flock with same unit type AND same swarm group
            if other_type != unit.unit_type { continue; }
            if other_group != unit.swarm_group { continue; }

            let diff = other_pos - pos;
            let dist = diff.length();

            if dist < boid_radius && dist > 0.1 {
                // Cohesion: move toward center of neighbors
                cohesion += other_pos;
                // Alignment: match velocity of neighbors
                alignment += other_vel;
                neighbors += 1;

                // Separation: avoid crowding
                if dist < separation_radius {
                    separation -= diff.normalize() * (separation_radius - dist) / separation_radius;
                }
            }
        }

        // Also separate from units of OTHER groups (but don't flock with them)
        for &(other_entity, other_pos, _, other_type, other_group) in &units {
            if entity == other_entity { continue; }
            if other_type != unit.unit_type { continue; }
            if other_group == unit.swarm_group { continue; }  // Already handled above

            let diff = pos - other_pos;
            let dist = diff.length();

            // Inter-group separation: push away from other groups
            if dist < 60.0 && dist > 0.1 {
                separation += diff.normalize() * (60.0 - dist) / 60.0 * 0.3;
            }
        }

        let boid_force = if neighbors > 0 {
            cohesion = (cohesion / neighbors as f32 - pos).normalize_or_zero() * 0.15;  // Slightly more cohesion within group
            alignment = (alignment / neighbors as f32).normalize_or_zero() * 0.2;       // Keep alignment
            cohesion + alignment + separation * 1.5                                      // Keep separation
        } else {
            // Even with no neighbors in group, apply inter-group separation
            separation
        };

        // Role-based goal direction
        let goal_dir = match unit.unit_type {
            // Converters: Stay very close to core
            UnitType::Converter => {
                if dist_from_center > 50.0 {
                    -pos.normalize_or_zero()  // Move toward core
                } else if dist_from_center < 30.0 {
                    pos.normalize_or_zero()   // Move away if too close
                } else {
                    // Slow orbit near core
                    let to_center = -pos.normalize_or_zero();
                    Vec2::new(-to_center.y, to_center.x) * 0.2
                }
            }
            // Harvesters: Orbit around base
            UnitType::Harvester => {
                if dist_from_center > 100.0 {
                    -pos.normalize_or_zero()
                } else if dist_from_center < 50.0 {
                    pos.normalize_or_zero()
                } else {
                    // Orbit: perpendicular to center direction
                    let to_center = -pos.normalize_or_zero();
                    Vec2::new(-to_center.y, to_center.x) * 0.5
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
                        (enemy_tf.translation.truncate() - pos).normalize_or_zero()
                    } else {
                        -pos.normalize_or_zero()
                    }
                } else if dist_from_center > 100.0 {
                    -pos.normalize_or_zero()
                } else {
                    Vec2::ZERO
                }
            }
            // Warriors: Intercept enemies closest to core
            UnitType::Warrior => {
                if wave.in_combat {
                    if let Some((enemy_tf, _)) = enemy_query.iter()
                        .min_by(|a, b| {
                            let da = a.0.translation.length();
                            let db = b.0.translation.length();
                            da.partial_cmp(&db).unwrap()
                        })
                    {
                        (enemy_tf.translation.truncate() - pos).normalize_or_zero()
                    } else {
                        -pos.normalize_or_zero()
                    }
                } else if dist_from_center > 80.0 {
                    -pos.normalize_or_zero()
                } else {
                    Vec2::ZERO
                }
            }
            _ => Vec2::ZERO,
        };

        // Combine boid forces with role-based movement
        let speed = match unit.unit_type {
            UnitType::Harvester => 25.0,
            UnitType::Drone => 70.0,
            UnitType::Warrior => 50.0,
            UnitType::Converter => 15.0,  // Very slow
            _ => 40.0,
        };

        let combined = (goal_dir * 1.0 + boid_force * 0.6).normalize_or_zero();
        let target_vel = combined * speed;

        // Smooth velocity change to reduce jitter
        let smoothing = 8.0 * time.delta_secs();
        vel.0 = vel.0.lerp(target_vel, smoothing.min(1.0));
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
            // Use get_entity to avoid despawning already-dead entities
            if let Ok(mut entity_commands) = commands.get_entity(entity) {
                entity_commands.despawn();
            }
        }
    }
}

// Update health bar sizes based on current health
fn update_health_bars(
    swarm_query: Query<(&SwarmUnit, &Children)>,
    enemy_query: Query<(&EnemyUnit, &Children)>,
    core_query: Query<(&HiveCore, &Children)>,
    mut bar_query: Query<(&mut Sprite, &mut Transform), With<HealthBar>>,
    mut core_bar_query: Query<(&mut Sprite, &mut Transform), (With<CoreHealthBar>, Without<HealthBar>)>,
) {
    // Update swarm unit health bars
    for (unit, children) in &swarm_query {
        let health_pct = (unit.health / unit.max_health).clamp(0.0, 1.0);
        for child in children.iter() {
            if let Ok((mut sprite, mut transform)) = bar_query.get_mut(child) {
                let bar_width = 12.0 * health_pct;
                sprite.custom_size = Some(Vec2::new(bar_width, 2.0));
                // Offset to keep bar left-aligned
                transform.translation.x = (bar_width - 12.0) / 2.0;

                // Color based on health
                sprite.color = if health_pct > 0.5 {
                    Color::srgb(0.2, 1.0, 0.2)
                } else if health_pct > 0.25 {
                    Color::srgb(1.0, 1.0, 0.2)
                } else {
                    Color::srgb(1.0, 0.2, 0.2)
                };
            }
        }
    }

    // Update enemy health bars
    for (enemy, children) in &enemy_query {
        let health_pct = (enemy.health / enemy.max_health).clamp(0.0, 1.0);
        for child in children.iter() {
            if let Ok((mut sprite, mut transform)) = bar_query.get_mut(child) {
                let bar_width = 14.0 * health_pct;
                sprite.custom_size = Some(Vec2::new(bar_width, 2.0));
                transform.translation.x = (bar_width - 14.0) / 2.0;

                sprite.color = if health_pct > 0.5 {
                    Color::srgb(1.0, 0.3, 0.1)
                } else if health_pct > 0.25 {
                    Color::srgb(1.0, 1.0, 0.2)
                } else {
                    Color::srgb(1.0, 0.2, 0.2)
                };
            }
        }
    }

    // Update core health bar
    for (core, children) in &core_query {
        let health_pct = (core.health / core.max_health).clamp(0.0, 1.0);
        for child in children.iter() {
            if let Ok((mut sprite, mut transform)) = core_bar_query.get_mut(child) {
                let bar_width = 50.0 * health_pct;
                sprite.custom_size = Some(Vec2::new(bar_width, 4.0));
                transform.translation.x = (bar_width - 50.0) / 2.0;

                // Purple to red gradient for core
                sprite.color = if health_pct > 0.5 {
                    Color::srgb(0.8, 0.4, 1.0)
                } else if health_pct > 0.25 {
                    Color::srgb(1.0, 0.5, 0.5)
                } else {
                    Color::srgb(1.0, 0.2, 0.2)
                };
            }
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
    all_units: Query<Entity, Or<(With<SwarmUnit>, With<EnemyUnit>, With<HiveCore>, With<EnemyProjectile>)>>,
) {
    if *state.get() == crate::game::GameState::GameOver && keyboard.just_pressed(KeyCode::KeyR) {
        // Despawn all game entities (including projectiles)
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
