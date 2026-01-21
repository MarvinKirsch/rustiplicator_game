use bevy::prelude::*;

use crate::components::UnitType;
use crate::resources::{GameData, SkillTree, ModifierType, MetaProgression};
use crate::systems::ReplicationQueue;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_hud)
            .add_systems(Update, (update_resource_text, update_unit_text, update_wave_text, update_legacy_text, update_info_text, handle_input));
    }
}

#[derive(Component)]
struct ResourceText;

#[derive(Component)]
struct UnitText;

#[derive(Component)]
struct WaveText;

#[derive(Component)]
struct InfoText;

#[derive(Component)]
struct LegacyText;

fn setup_hud(mut commands: Commands) {
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        })
        .with_children(|parent| {
            // Resources
            parent.spawn((
                Text::new("Resources: ..."),
                TextFont { font_size: 20.0, ..default() },
                TextColor(Color::srgb(0.0, 1.0, 0.5)),
                ResourceText,
            ));

            // Units
            parent.spawn((
                Text::new("Units: ..."),
                TextFont { font_size: 18.0, ..default() },
                TextColor(Color::srgb(0.8, 0.8, 1.0)),
                UnitText,
                Node { margin: UiRect::top(Val::Px(5.0)), ..default() },
            ));

            // Wave status
            parent.spawn((
                Text::new("Wave: ..."),
                TextFont { font_size: 18.0, ..default() },
                TextColor(Color::srgb(1.0, 0.8, 0.2)),
                WaveText,
                Node { margin: UiRect::top(Val::Px(5.0)), ..default() },
            ));

            // Legacy Points (meta progression)
            parent.spawn((
                Text::new("Legacy: ..."),
                TextFont { font_size: 16.0, ..default() },
                TextColor(Color::srgb(0.8, 0.6, 1.0)),
                LegacyText,
                Node { margin: UiRect::top(Val::Px(5.0)), ..default() },
            ));

            // Spacer
            parent.spawn(Node { flex_grow: 1.0, ..default() });

            // Controls
            parent.spawn((
                Text::new("[H]Harv [S]Scout [D]Drone [W]War [C]Conv [G]Guard  [T]Skills  [R]Restart"),
                TextFont { font_size: 14.0, ..default() },
                TextColor(Color::srgb(0.5, 0.5, 0.5)),
                InfoText,
            ));
        });
}

fn update_resource_text(game_data: Res<GameData>, mut query: Query<&mut Text, With<ResourceText>>) {
    for mut text in &mut query {
        let r = &game_data.resources;
        **text = format!(
            "Biomass: {:.0}  Metal: {:.0}  Energy: {:.0}  Data: {:.0}",
            r.biomass, r.metal, r.energy, r.data
        );
    }
}

fn update_unit_text(
    game_data: Res<GameData>,
    queue: Res<ReplicationQueue>,
    mut query: Query<&mut Text, With<UnitText>>,
) {
    for mut text in &mut query {
        let u = &game_data.units;
        let queue_size: u32 = queue.queue.iter().map(|o| o.count).sum();
        **text = format!(
            "{}H {}S {}D {}W {}C {}G | Queue: {}",
            u.get(UnitType::Harvester),
            u.get(UnitType::Scout),
            u.get(UnitType::Drone),
            u.get(UnitType::Warrior),
            u.get(UnitType::Converter),
            u.get(UnitType::Guardian),
            queue_size
        );
    }
}

fn update_wave_text(
    wave: Option<Res<crate::systems::WaveState>>,
    core_query: Query<&crate::systems::wave::HiveCore>,
    game_data: Res<GameData>,
    mut query: Query<&mut Text, With<WaveText>>,
) {
    let Some(wave) = wave else { return };
    let core_hp = core_query.iter().next().map(|c| c.health).unwrap_or(0.0);

    for mut text in &mut query {
        if core_hp <= 0.0 {
            // Calculate what was earned
            let earned_lp = MetaProgression::calculate_run_reward(
                wave.wave_number,
                game_data.stats.total_enemies_destroyed
            );
            **text = format!(
                "GAME OVER! Wave {} | +{} LP | [1-8] Buy Upgrades | [R] Restart",
                wave.wave_number, earned_lp
            );
        } else if wave.in_combat {
            **text = format!("WAVE {} - COMBAT! | Core: {:.0}%", wave.wave_number + 1, core_hp);
        } else {
            **text = format!("Wave {} | Core: {:.0}% | Next wave in {:.0}s", wave.wave_number, core_hp, wave.wave_cooldown.max(0.0));
        }
    }
}

fn update_legacy_text(
    meta: Res<MetaProgression>,
    mut query: Query<&mut Text, With<LegacyText>>,
) {
    for mut text in &mut query {
        let bonuses = &meta.upgrades;
        let mut active_bonuses = Vec::new();

        if bonuses.unit_damage > 0 {
            active_bonuses.push(format!("+{}% Dmg", bonuses.unit_damage * 5));
        }
        if bonuses.unit_hp > 0 {
            active_bonuses.push(format!("+{}% HP", bonuses.unit_hp * 5));
        }
        if bonuses.resource_gain > 0 {
            active_bonuses.push(format!("+{}% Res", bonuses.resource_gain * 5));
        }
        if bonuses.core_hp > 0 {
            active_bonuses.push(format!("+{} Core", bonuses.core_hp * 10));
        }

        let bonus_str = if active_bonuses.is_empty() {
            String::new()
        } else {
            format!(" | {}", active_bonuses.join(" "))
        };

        **text = format!(
            "LP: {} | Best: W{} | Runs: {}{}",
            meta.legacy_points,
            meta.best_wave,
            meta.total_runs,
            bonus_str
        );
    }
}

fn update_info_text(
    state: Res<State<crate::game::GameState>>,
    meta: Res<MetaProgression>,
    mut query: Query<&mut Text, With<InfoText>>,
) {
    use crate::resources::MetaUpgradeType;

    for mut text in &mut query {
        if *state.get() == crate::game::GameState::GameOver {
            // Show upgrade options with costs
            let upgrades = [
                (MetaUpgradeType::StartingMetal, "1:Metal"),
                (MetaUpgradeType::StartingEnergy, "2:Energy"),
                (MetaUpgradeType::CoreHP, "3:Core"),
                (MetaUpgradeType::StartingHarvesters, "4:Harv"),
                (MetaUpgradeType::StartingDrones, "5:Drone"),
                (MetaUpgradeType::UnitDamage, "6:Dmg"),
                (MetaUpgradeType::UnitHP, "7:HP"),
                (MetaUpgradeType::ResourceGain, "8:Res"),
            ];

            let upgrade_strs: Vec<String> = upgrades.iter().map(|(t, name)| {
                let cost = meta.upgrades.upgrade_cost(*t);
                let affordable = if meta.legacy_points >= cost { "" } else { "*" };
                format!("{}({}{}) ", name, cost, affordable)
            }).collect();

            **text = format!("UPGRADES: {}  [R] Restart", upgrade_strs.join(""));
        } else {
            **text = "[H]Harv [S]Scout [D]Drone [W]War [C]Conv [G]Guard  [T]Skills".to_string();
        }
    }
}

fn handle_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    state: Res<State<crate::game::GameState>>,
    mut game_data: ResMut<GameData>,
    mut queue: ResMut<ReplicationQueue>,
    mut meta: ResMut<MetaProgression>,
    skill_tree: Option<Res<SkillTree>>,
) {
    use crate::systems::ReplicationOrder;
    use crate::resources::MetaUpgradeType;

    // During Game Over, allow spending Legacy Points on upgrades
    if *state.get() == crate::game::GameState::GameOver {
        // Display upgrade options in the info text
        let upgrade_keys = [
            (KeyCode::Digit1, MetaUpgradeType::StartingMetal, "Metal"),
            (KeyCode::Digit2, MetaUpgradeType::StartingEnergy, "Energy"),
            (KeyCode::Digit3, MetaUpgradeType::CoreHP, "Core HP"),
            (KeyCode::Digit4, MetaUpgradeType::StartingHarvesters, "Harvesters"),
            (KeyCode::Digit5, MetaUpgradeType::StartingDrones, "Drones"),
            (KeyCode::Digit6, MetaUpgradeType::UnitDamage, "Damage"),
            (KeyCode::Digit7, MetaUpgradeType::UnitHP, "Unit HP"),
            (KeyCode::Digit8, MetaUpgradeType::ResourceGain, "Resources"),
        ];

        for (key, upgrade_type, _name) in upgrade_keys {
            if keyboard.just_pressed(key) {
                let cost = meta.upgrades.upgrade_cost(upgrade_type);
                if meta.legacy_points >= cost {
                    meta.legacy_points -= cost;
                    meta.upgrades.increment(upgrade_type);
                }
            }
        }
        return;  // Don't process unit building during game over
    }

    // Get cost reduction modifier from skill tree
    let cost_modifier = skill_tree
        .as_ref()
        .map(|st| st.get_modifier(ModifierType::ReplicationCost))
        .unwrap_or(1.0);

    // Helper to apply cost modifier
    let apply_cost = |base: f64| -> f64 { base * cost_modifier };

    // Tier 1 units: Metal + Energy only
    // Harvester: 10 metal, 5 energy
    let harv_metal = apply_cost(10.0);
    let harv_energy = apply_cost(5.0);
    if keyboard.just_pressed(KeyCode::KeyH)
        && game_data.resources.metal >= harv_metal
        && game_data.resources.energy >= harv_energy
    {
        game_data.resources.metal -= harv_metal;
        game_data.resources.energy -= harv_energy;
        queue.queue.push(ReplicationOrder { unit_type: UnitType::Harvester, count: 1 });
    }

    // Scout: 8 metal, 5 energy (cheap, fast recon)
    let scout_metal = apply_cost(8.0);
    let scout_energy = apply_cost(5.0);
    if keyboard.just_pressed(KeyCode::KeyS)
        && game_data.resources.metal >= scout_metal
        && game_data.resources.energy >= scout_energy
    {
        game_data.resources.metal -= scout_metal;
        game_data.resources.energy -= scout_energy;
        queue.queue.push(ReplicationOrder { unit_type: UnitType::Scout, count: 1 });
    }

    // Drone: 12 metal, 8 energy (reduced from 15/10)
    let drone_metal = apply_cost(12.0);
    let drone_energy = apply_cost(8.0);
    if keyboard.just_pressed(KeyCode::KeyD)
        && game_data.resources.metal >= drone_metal
        && game_data.resources.energy >= drone_energy
    {
        game_data.resources.metal -= drone_metal;
        game_data.resources.energy -= drone_energy;
        queue.queue.push(ReplicationOrder { unit_type: UnitType::Drone, count: 1 });
    }

    // Warrior: 20 metal, 15 energy (tier 2 but metal-only for now)
    let warr_metal = apply_cost(20.0);
    let warr_energy = apply_cost(15.0);
    if keyboard.just_pressed(KeyCode::KeyW)
        && game_data.resources.metal >= warr_metal
        && game_data.resources.energy >= warr_energy
    {
        game_data.resources.metal -= warr_metal;
        game_data.resources.energy -= warr_energy;
        queue.queue.push(ReplicationOrder { unit_type: UnitType::Warrior, count: 1 });
    }

    // Converter: 25 metal, 15 energy (converts biomass to metal)
    let conv_metal = apply_cost(25.0);
    let conv_energy = apply_cost(15.0);
    if keyboard.just_pressed(KeyCode::KeyC)
        && game_data.resources.metal >= conv_metal
        && game_data.resources.energy >= conv_energy
    {
        game_data.resources.metal -= conv_metal;
        game_data.resources.energy -= conv_energy;
        queue.queue.push(ReplicationOrder { unit_type: UnitType::Converter, count: 1 });
    }

    // Guardian: 30 metal, 20 energy (defensive unit)
    let guard_metal = apply_cost(30.0);
    let guard_energy = apply_cost(20.0);
    if keyboard.just_pressed(KeyCode::KeyG)
        && game_data.resources.metal >= guard_metal
        && game_data.resources.energy >= guard_energy
    {
        game_data.resources.metal -= guard_metal;
        game_data.resources.energy -= guard_energy;
        queue.queue.push(ReplicationOrder { unit_type: UnitType::Guardian, count: 1 });
    }
}
