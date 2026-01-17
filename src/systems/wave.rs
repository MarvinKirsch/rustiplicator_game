use bevy::prelude::*;
use rand::Rng;
use std::f32::consts::PI;

use crate::components::UnitType;
use crate::resources::{GameData, SkillTree, ModifierType};
use crate::systems::ReplicationQueue;

// Components
#[derive(Component)]
pub struct SwarmUnit {
    pub unit_type: UnitType,
    pub health: f32,
    pub max_health: f32,
    pub damage: f32,
    pub swarm_group: u8,  // 0-3, units only flock with same group
    pub collected_metal: f64,    // For drone self-replication
    pub collected_energy: f64,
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
    // Human/Metal enemies (drop metal)
    Soldier,   // Basic infantry
    Scout,     // Fast recon unit
    Tank,      // Armored vehicle
    Squad,     // Group of soldiers
    // Biomass enemies (drop biomass)
    Blob,      // Slow, high HP organic creature
    Swarmling, // Small fast organic, spawns in groups
    BioTank,   // Organic tank variant, drops both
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

// Resource drop from dead enemies
#[derive(Component, Clone, Copy, PartialEq)]
pub enum ResourceType {
    Biomass,
    Metal,
    Energy,
}

#[derive(Component)]
pub struct ResourceDrop {
    pub resource_type: ResourceType,
    pub amount: f64,
    pub lifetime: f32,  // Expires after this many seconds
}

// Timer for tank shooting
#[derive(Component)]
pub struct ShootTimer(pub f32);

// Resources
#[derive(Resource)]
pub struct WaveState {
    pub wave_number: u32,
    pub enemies_remaining: u32,
    pub enemies_to_spawn: u32,
    pub in_combat: bool,
    pub spawn_timer: f32,
    pub wave_cooldown: f32,  // Time between waves
}

impl Default for WaveState {
    fn default() -> Self {
        Self {
            wave_number: 0,
            enemies_remaining: 0,
            enemies_to_spawn: 0,
            in_combat: false,
            spawn_timer: 0.0,
            wave_cooldown: 3.0,  // Start first wave after 3 seconds
        }
    }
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
                converter_damage_aura,
                handle_combat,
                projectile_hits,
                enemies_attack_core,
                update_resource_drops,
                harvester_collect_drops,
                drone_self_replicate,
                update_health_bars,
                check_wave_complete,
                check_game_over,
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

fn get_unit_stats(unit_type: UnitType) -> (f32, f32, Color, f32) {
    match unit_type {
        UnitType::Harvester => (20.0, 0.0, Color::srgb(0.2, 0.8, 0.2), 10.0),   // Green, no attack
        UnitType::Drone => (45.0, 5.0, Color::srgb(0.4, 0.4, 1.0), 10.0),       // Blue, buffed HP from 30->45
        UnitType::Warrior => (60.0, 12.0, Color::srgb(0.8, 0.2, 0.2), 10.0),    // Red
        UnitType::Converter => (80.0, 0.0, Color::srgb(0.9, 0.6, 0.1), 16.0),   // Orange-gold, no attack, aura only
        UnitType::Guardian => (70.0, 8.0, Color::srgb(0.6, 0.3, 0.8), 12.0),    // Purple, defensive
        _ => (25.0, 3.0, Color::srgb(0.6, 0.6, 0.6), 10.0),
    }
}

fn spawn_swarm_unit(commands: &mut Commands, rng: &mut impl Rng, unit_type: UnitType, swarm_group: u8) {
    let (health, damage, color, size) = get_unit_stats(unit_type);

    // Spawn near center, with group-based offset
    let group_offset = swarm_group as f32 * PI / 2.0;  // Each group starts at different angle
    let angle = rng.random_range(0.0..PI * 0.4) + group_offset;
    let dist = rng.random_range(50.0..120.0);
    let x = angle.cos() * dist;
    let y = angle.sin() * dist;

    commands.spawn((
        Sprite {
            color,
            custom_size: Some(Vec2::new(size, size)),
            ..default()
        },
        Transform::from_xyz(x, y, 0.0),
        SwarmUnit {
            unit_type,
            health,
            max_health: health,
            damage,
            swarm_group,
            collected_metal: 0.0,
            collected_energy: 0.0,
        },
        Velocity(Vec2::ZERO),
    )).with_children(|parent| {
        // Health bar background (dark)
        let bar_width = size + 2.0;
        parent.spawn((
            Sprite {
                color: Color::srgb(0.2, 0.2, 0.2),
                custom_size: Some(Vec2::new(bar_width, 2.0)),
                ..default()
            },
            Transform::from_xyz(0.0, size / 2.0 + 4.0, 0.1),
        ));
        // Health bar foreground (green)
        parent.spawn((
            Sprite {
                color: Color::srgb(0.2, 1.0, 0.2),
                custom_size: Some(Vec2::new(bar_width, 2.0)),
                ..default()
            },
            Transform::from_xyz(0.0, size / 2.0 + 4.0, 0.2),
            HealthBar,
        ));

        // Center dot for player unit identification
        parent.spawn((
            Sprite {
                color: Color::srgb(0.1, 0.1, 0.1),  // Dark dot
                custom_size: Some(Vec2::new(3.0, 3.0)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 0.5),
        ));
    });
}

// Spawn a unit at a specific position (used for drone self-replication)
fn spawn_swarm_unit_at(commands: &mut Commands, unit_type: UnitType, pos: Vec2, swarm_group: u8) {
    let (health, damage, color, size) = get_unit_stats(unit_type);

    commands.spawn((
        Sprite {
            color,
            custom_size: Some(Vec2::new(size, size)),
            ..default()
        },
        Transform::from_xyz(pos.x, pos.y, 0.0),
        SwarmUnit {
            unit_type,
            health,
            max_health: health,
            damage,
            swarm_group,
            collected_metal: 0.0,
            collected_energy: 0.0,
        },
        Velocity(Vec2::ZERO),
    )).with_children(|parent| {
        // Health bar background (dark)
        let bar_width = size + 2.0;
        parent.spawn((
            Sprite {
                color: Color::srgb(0.2, 0.2, 0.2),
                custom_size: Some(Vec2::new(bar_width, 2.0)),
                ..default()
            },
            Transform::from_xyz(0.0, size / 2.0 + 4.0, 0.1),
        ));
        // Health bar foreground (green)
        parent.spawn((
            Sprite {
                color: Color::srgb(0.2, 1.0, 0.2),
                custom_size: Some(Vec2::new(bar_width, 2.0)),
                ..default()
            },
            Transform::from_xyz(0.0, size / 2.0 + 4.0, 0.2),
            HealthBar,
        ));

        // Center dot for player unit identification
        parent.spawn((
            Sprite {
                color: Color::srgb(0.1, 0.1, 0.1),  // Dark dot
                custom_size: Some(Vec2::new(3.0, 3.0)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 0.5),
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
    let mut guard = 0u32;
    for unit in &existing_units {
        match unit.unit_type {
            UnitType::Harvester => harv += 1,
            UnitType::Drone => drone += 1,
            UnitType::Warrior => warr += 1,
            UnitType::Converter => conv += 1,
            UnitType::Guardian => guard += 1,
            _ => {}
        }
    }

    let mut rng = rand::rng();

    // Spawn missing units
    let need_harv = game_data.units.get(UnitType::Harvester).saturating_sub(harv);
    let need_drone = game_data.units.get(UnitType::Drone).saturating_sub(drone);
    let need_warr = game_data.units.get(UnitType::Warrior).saturating_sub(warr);
    let need_conv = game_data.units.get(UnitType::Converter).saturating_sub(conv);
    let need_guard = game_data.units.get(UnitType::Guardian).saturating_sub(guard);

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
    for _ in 0..need_guard {
        let group = group_counter.0 % NUM_SWARM_GROUPS;
        group_counter.0 = group_counter.0.wrapping_add(1);
        spawn_swarm_unit(&mut commands, &mut rng, UnitType::Guardian, group);
    }
}

fn spawn_enemies_circle(
    mut commands: Commands,
    mut wave: ResMut<WaveState>,
    time: Res<Time>,
) {
    // Auto-start next wave after cooldown
    if !wave.in_combat {
        wave.wave_cooldown -= time.delta_secs();
        if wave.wave_cooldown <= 0.0 {
            // Start new wave
            wave.in_combat = true;
            wave.enemies_to_spawn = 5 + wave.wave_number * 3;
            wave.enemies_remaining = 0;
            wave.spawn_timer = 0.0;
        }
        return;
    }

    if wave.enemies_to_spawn == 0 {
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
            EnemyType::Squad | EnemyType::Swarmling => rng.random_range(4..=8).min(wave.enemies_to_spawn),
            EnemyType::Tank | EnemyType::BioTank => 1.min(wave.enemies_to_spawn),
            EnemyType::Blob => rng.random_range(1..=2).min(wave.enemies_to_spawn),  // Blobs come in small groups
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

    // Later waves get harder enemy types and introduce biomass enemies
    if wave_number < 2 {
        // Early: just soldiers
        EnemyType::Soldier
    } else if wave_number < 4 {
        // Wave 2-3: soldiers, scouts, and first biomass (blobs)
        if roll < 0.5 { EnemyType::Soldier }
        else if roll < 0.7 { EnemyType::Scout }
        else { EnemyType::Blob }  // Slow biomass enemies
    } else if wave_number < 6 {
        // Wave 4-5: add swarmlings and squads
        if roll < 0.3 { EnemyType::Soldier }
        else if roll < 0.45 { EnemyType::Scout }
        else if roll < 0.6 { EnemyType::Squad }
        else if roll < 0.8 { EnemyType::Blob }
        else { EnemyType::Swarmling }
    } else if wave_number < 8 {
        // Wave 6-7: add tanks
        if roll < 0.2 { EnemyType::Soldier }
        else if roll < 0.35 { EnemyType::Scout }
        else if roll < 0.5 { EnemyType::Squad }
        else if roll < 0.65 { EnemyType::Blob }
        else if roll < 0.8 { EnemyType::Swarmling }
        else { EnemyType::Tank }
    } else {
        // Wave 8+: all types including bio-tanks
        if roll < 0.15 { EnemyType::Soldier }
        else if roll < 0.25 { EnemyType::Scout }
        else if roll < 0.4 { EnemyType::Squad }
        else if roll < 0.55 { EnemyType::Blob }
        else if roll < 0.7 { EnemyType::Swarmling }
        else if roll < 0.85 { EnemyType::Tank }
        else { EnemyType::BioTank }
    }
}

fn spawn_enemy(commands: &mut Commands, x: f32, y: f32, enemy_type: EnemyType, wave_number: u32) {
    let wave_scale = 1.0 + wave_number as f32 * 0.15;

    let (health, damage, speed, size, color, biomass, metal) = match enemy_type {
        // Human/Metal enemies
        EnemyType::Soldier => (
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
        EnemyType::Squad => (
            8.0 * wave_scale,
            1.5 * wave_scale,
            55.0,
            6.0,
            Color::srgb(1.0, 0.5, 0.8),  // Pink
            2.0, 0.5
        ),
        // Biomass enemies (organic, green-themed)
        EnemyType::Blob => (
            40.0 * wave_scale,  // High HP
            2.0 * wave_scale,   // Low damage
            20.0,               // Very slow
            18.0,               // Large
            Color::srgb(0.2, 0.7, 0.3),  // Green
            15.0, 2.0           // Lots of biomass, little metal
        ),
        EnemyType::Swarmling => (
            6.0 * wave_scale,   // Low HP
            1.0 * wave_scale,   // Low damage
            70.0,               // Fast
            5.0,                // Small
            Color::srgb(0.4, 0.8, 0.2),  // Bright green
            4.0, 0.5            // Small biomass drop
        ),
        EnemyType::BioTank => (
            100.0 * wave_scale, // Very high HP
            8.0 * wave_scale,   // Medium-high damage
            12.0,               // Very slow
            24.0,               // Largest
            Color::srgb(0.3, 0.5, 0.2),  // Dark green
            25.0, 15.0          // Lots of both resources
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

    // Add shoot timer for tanks and bio-tanks
    if enemy_type == EnemyType::Tank || enemy_type == EnemyType::BioTank {
        // Bio-tanks shoot slower but deal more splash damage (same component, different behavior in future)
        let shoot_interval = if enemy_type == EnemyType::BioTank { 3.0 } else { 2.0 };
        entity.insert(ShootTimer(shoot_interval));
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
            EnemyType::Soldier | EnemyType::Squad | EnemyType::Tank => {
                // Simple: head directly to core
                velocity.0 = to_core * enemy.speed + boundary_force;
            }

            EnemyType::Scout | EnemyType::Swarmling => {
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

            EnemyType::Blob | EnemyType::BioTank => {
                // Slow but relentless, ignores player units, heads straight to core
                velocity.0 = to_core * enemy.speed + boundary_force;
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
            EnemyType::Squad => 12.0,  // Already handled by boid separation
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

// Converters emit a damage aura that hurts nearby enemies
fn converter_damage_aura(
    time: Res<Time>,
    swarm_query: Query<(&Transform, &SwarmUnit)>,
    mut enemy_query: Query<(&Transform, &mut EnemyUnit)>,
) {
    let aura_radius = 50.0;
    let aura_dps = 3.0;  // Damage per second

    // Find all converters
    for (conv_tf, unit) in &swarm_query {
        if unit.unit_type != UnitType::Converter { continue; }

        let conv_pos = conv_tf.translation.truncate();

        // Damage nearby enemies
        for (enemy_tf, mut enemy) in &mut enemy_query {
            let dist = conv_pos.distance(enemy_tf.translation.truncate());
            if dist < aura_radius {
                // More damage the closer they are
                let damage = aura_dps * (1.0 - dist / aura_radius) * time.delta_secs();
                enemy.health -= damage;
            }
        }
    }
}

fn handle_combat(
    mut commands: Commands,
    mut game_data: ResMut<GameData>,
    skill_tree: Option<Res<SkillTree>>,
    mut swarm_query: Query<(Entity, &Transform, &mut SwarmUnit), Without<EnemyUnit>>,
    mut enemy_query: Query<(Entity, &Transform, &mut EnemyUnit), Without<SwarmUnit>>,
) {
    use std::collections::HashSet;
    let mut dead_enemies: HashSet<Entity> = HashSet::new();
    let mut dead_swarm: HashSet<Entity> = HashSet::new();

    // Calculate swarm bonus: +X% damage per 10 units
    let total_units = game_data.units.total();
    let swarm_bonus_per_10 = skill_tree
        .as_ref()
        .map(|st| st.get_modifier(ModifierType::SwarmBonus) - 1.0)  // Get the bonus amount (starts at 1.0)
        .unwrap_or(0.0);
    let damage_multiplier = 1.0 + (total_units as f64 / 10.0) * swarm_bonus_per_10;

    for (swarm_entity, swarm_tf, mut swarm) in &mut swarm_query {
        if dead_swarm.contains(&swarm_entity) { continue; }

        for (enemy_entity, enemy_tf, mut enemy) in &mut enemy_query {
            if dead_enemies.contains(&enemy_entity) { continue; }

            let dist = swarm_tf.translation.distance(enemy_tf.translation);

            if dist < 40.0 {
                // Aggro on contact
                enemy.aggro = true;

                // Combat with swarm damage bonus
                let boosted_damage = swarm.damage as f64 * damage_multiplier;
                enemy.health -= boosted_damage as f32 * 0.1;
                swarm.health -= enemy.damage * 0.05;

                if enemy.health <= 0.0 && !dead_enemies.contains(&enemy_entity) {
                    // Spawn resource drops instead of direct resource gain
                    let pos = enemy_tf.translation.truncate();
                    spawn_resource_drop(&mut commands, pos, ResourceType::Metal, enemy.reward_metal);
                    if enemy.reward_biomass > 0.0 {
                        spawn_resource_drop(&mut commands, pos + Vec2::new(5.0, 0.0), ResourceType::Biomass, enemy.reward_biomass);
                    }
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
    drop_query: Query<&Transform, With<ResourceDrop>>,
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
            // Harvesters: Seek resource drops, or orbit base if none
            UnitType::Harvester => {
                // Find nearest resource drop
                if let Some(drop_tf) = drop_query.iter()
                    .min_by(|a, b| {
                        let da = a.translation.truncate().distance(pos);
                        let db = b.translation.truncate().distance(pos);
                        da.partial_cmp(&db).unwrap()
                    })
                {
                    let drop_pos = drop_tf.translation.truncate();
                    let dist_to_drop = pos.distance(drop_pos);
                    if dist_to_drop > 10.0 {
                        // Move toward drop
                        (drop_pos - pos).normalize_or_zero()
                    } else {
                        // Very close, slow down
                        (drop_pos - pos).normalize_or_zero() * 0.3
                    }
                } else {
                    // No drops, orbit base
                    if dist_from_center > 100.0 {
                        -pos.normalize_or_zero()
                    } else if dist_from_center < 50.0 {
                        pos.normalize_or_zero()
                    } else {
                        let to_center = -pos.normalize_or_zero();
                        Vec2::new(-to_center.y, to_center.x) * 0.5
                    }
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
            // Guardians: Patrol between core and harvesters, intercept threats
            UnitType::Guardian => {
                if wave.in_combat {
                    // Find enemies closest to harvesters or core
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
                } else {
                    // Patrol between core and outer area
                    if dist_from_center > 120.0 {
                        -pos.normalize_or_zero()
                    } else if dist_from_center < 60.0 {
                        pos.normalize_or_zero()
                    } else {
                        // Slow patrol orbit
                        let to_center = -pos.normalize_or_zero();
                        Vec2::new(-to_center.y, to_center.x) * 0.3
                    }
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
            UnitType::Guardian => 35.0,   // Medium speed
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
        wave.wave_cooldown = 3.0;  // 3 seconds until next wave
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
    all_units: Query<Entity, Or<(With<SwarmUnit>, With<EnemyUnit>, With<HiveCore>, With<EnemyProjectile>, With<ResourceDrop>)>>,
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

// Waves are now automatic - no manual input needed
// This function is kept for potential future manual controls

// Spawn a resource drop at position
fn spawn_resource_drop(commands: &mut Commands, pos: Vec2, resource_type: ResourceType, amount: f64) {
    let color = match resource_type {
        ResourceType::Biomass => Color::srgb(0.1, 0.8, 0.3),  // Bright green
        ResourceType::Metal => Color::srgb(0.6, 0.6, 0.7),    // Silver
        ResourceType::Energy => Color::srgb(0.3, 0.7, 1.0),   // Cyan
    };

    // Small offset for visual variety
    let mut rng = rand::rng();
    let offset = Vec2::new(
        rng.random_range(-8.0..8.0),
        rng.random_range(-8.0..8.0),
    );

    commands.spawn((
        Sprite {
            color,
            custom_size: Some(Vec2::new(6.0, 6.0)),
            ..default()
        },
        Transform::from_xyz(pos.x + offset.x, pos.y + offset.y, 0.3),
        ResourceDrop {
            resource_type,
            amount,
            lifetime: 30.0,  // 30 seconds before expiring
        },
    ));
}

// Update resource drop lifetimes, despawn expired ones
fn update_resource_drops(
    mut commands: Commands,
    time: Res<Time>,
    mut drops: Query<(Entity, &mut ResourceDrop)>,
) {
    for (entity, mut drop) in &mut drops {
        drop.lifetime -= time.delta_secs();
        if drop.lifetime <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

// Harvesters and Drones collect nearby resource drops
fn harvester_collect_drops(
    mut commands: Commands,
    mut game_data: ResMut<GameData>,
    skill_tree: Option<Res<SkillTree>>,
    mut swarm_units: Query<(&Transform, &mut SwarmUnit)>,
    drops: Query<(Entity, &Transform, &ResourceDrop)>,
) {
    use std::collections::HashSet;
    let mut collected_drops: HashSet<Entity> = HashSet::new();

    // Apply harvest speed modifier to collection radius
    let harvest_modifier = skill_tree
        .as_ref()
        .map(|st| st.get_modifier(ModifierType::HarvestSpeed))
        .unwrap_or(1.0) as f32;

    let harvester_collect_radius = 30.0 * harvest_modifier;
    let drone_collect_radius = 20.0;  // Drones don't benefit from harvest speed

    // Find all harvesters and drones
    for (unit_tf, mut unit) in &mut swarm_units {
        let is_harvester = unit.unit_type == UnitType::Harvester;
        let is_drone = unit.unit_type == UnitType::Drone;

        if !is_harvester && !is_drone { continue; }

        let unit_pos = unit_tf.translation.truncate();
        let collect_radius = if is_harvester { harvester_collect_radius } else { drone_collect_radius };

        // Check for nearby drops
        for (drop_entity, drop_tf, drop) in &drops {
            if collected_drops.contains(&drop_entity) { continue; }

            let dist = unit_pos.distance(drop_tf.translation.truncate());
            if dist < collect_radius {
                if is_harvester {
                    // Harvesters deposit directly to base resources
                    match drop.resource_type {
                        ResourceType::Biomass => game_data.resources.biomass += drop.amount,
                        ResourceType::Metal => game_data.resources.metal += drop.amount,
                        ResourceType::Energy => game_data.resources.energy += drop.amount,
                    }
                } else {
                    // Drones collect into their own storage for self-replication
                    match drop.resource_type {
                        ResourceType::Metal => unit.collected_metal += drop.amount,
                        ResourceType::Energy => unit.collected_energy += drop.amount,
                        ResourceType::Biomass => {
                            // Drones don't care about biomass, deposit to base
                            game_data.resources.biomass += drop.amount;
                        }
                    }
                }
                collected_drops.insert(drop_entity);
            }
        }
    }

    // Despawn collected drops
    for entity in collected_drops {
        commands.entity(entity).despawn();
    }
}

// Drones self-replicate when they collect enough resources
fn drone_self_replicate(
    mut commands: Commands,
    mut game_data: ResMut<GameData>,
    mut swarm_units: Query<(&Transform, &mut SwarmUnit)>,
    mut group_counter: ResMut<SwarmGroupCounter>,
) {
    let metal_cost = 15.0;   // Same as normal drone cost
    let energy_cost = 10.0;

    let mut new_drones: Vec<(Vec2, u8)> = Vec::new();

    for (transform, mut unit) in &mut swarm_units {
        if unit.unit_type != UnitType::Drone { continue; }

        // Check if drone has enough resources to replicate
        if unit.collected_metal >= metal_cost && unit.collected_energy >= energy_cost {
            // Consume resources
            unit.collected_metal -= metal_cost;
            unit.collected_energy -= energy_cost;

            // Spawn new drone near this one
            let pos = transform.translation.truncate();
            let group = group_counter.0 % NUM_SWARM_GROUPS;
            group_counter.0 = group_counter.0.wrapping_add(1);

            new_drones.push((pos, group));

            // Update game data
            game_data.units.add(UnitType::Drone, 1);
            game_data.stats.total_units_produced += 1;
        }
    }

    // Spawn new drones
    let mut rng = rand::rng();
    for (pos, group) in new_drones {
        // Spawn slightly offset from parent drone
        let offset = Vec2::new(
            rng.random_range(-15.0..15.0),
            rng.random_range(-15.0..15.0),
        );
        spawn_swarm_unit_at(&mut commands, UnitType::Drone, pos + offset, group);
    }
}
