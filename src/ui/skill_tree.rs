use bevy::prelude::*;

use crate::game::GameState;
use crate::resources::{SkillTree, SkillBranch};

pub struct SkillTreePlugin;

impl Plugin for SkillTreePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, toggle_skill_tree)
            .add_systems(OnEnter(GameState::SkillTree), setup_skill_tree_ui)
            .add_systems(OnExit(GameState::SkillTree), cleanup_skill_tree_ui)
            .add_systems(
                Update,
                (update_skill_tree_ui, handle_skill_selection, check_rebuild)
                    .run_if(in_state(GameState::SkillTree)),
            );
    }
}

// Marker for skill tree UI root
#[derive(Component)]
struct SkillTreeUI;

// Marker for skill nodes with their skill ID
#[derive(Component)]
struct SkillNode(String);

// Marker for data display
#[derive(Component)]
struct DataDisplay;

// Marker for skill info panel
#[derive(Component)]
struct SkillInfoPanel;

// Currently selected skill
#[derive(Resource, Default)]
struct SelectedSkill(Option<String>);

// Marker resource to trigger UI rebuild
#[derive(Resource)]
struct RebuildSkillTree;

fn toggle_skill_tree(
    keyboard: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::KeyT) {
        match state.get() {
            GameState::Playing => {
                next_state.set(GameState::SkillTree);
            }
            GameState::SkillTree => {
                next_state.set(GameState::Playing);
            }
            _ => {}
        }
    }

    // ESC to close skill tree
    if keyboard.just_pressed(KeyCode::Escape) && *state.get() == GameState::SkillTree {
        next_state.set(GameState::Playing);
    }
}

fn setup_skill_tree_ui(
    mut commands: Commands,
    skill_tree: Res<SkillTree>,
) {
    commands.insert_resource(SelectedSkill::default());

    spawn_skill_tree_panel(&mut commands, &skill_tree);
}

fn spawn_skill_tree_panel(commands: &mut Commands, skill_tree: &SkillTree) {
    // Main container - semi-transparent overlay
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.85)),
            SkillTreeUI,
        ))
        .with_children(|parent| {
            // Title
            parent.spawn((
                Text::new("SKILL TREE"),
                TextFont { font_size: 32.0, ..default() },
                TextColor(Color::srgb(0.8, 0.4, 1.0)),
                Node { margin: UiRect::bottom(Val::Px(10.0)), ..default() },
            ));

            // Data display
            parent.spawn((
                Text::new("Data: 0"),
                TextFont { font_size: 20.0, ..default() },
                TextColor(Color::srgb(0.2, 1.0, 0.8)),
                DataDisplay,
                Node { margin: UiRect::bottom(Val::Px(20.0)), ..default() },
            ));

            // Skill tree grid container
            parent
                .spawn(Node {
                    width: Val::Percent(95.0),
                    height: Val::Px(450.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceEvenly,
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                })
                .with_children(|grid| {
                    // Efficiency branch
                    spawn_branch(grid, skill_tree, SkillBranch::Efficiency, "EFFICIENCY", Color::srgb(0.2, 0.8, 0.2));

                    // Replication branch
                    spawn_branch(grid, skill_tree, SkillBranch::Replication, "REPLICATION", Color::srgb(0.4, 0.4, 1.0));

                    // Swarm branch
                    spawn_branch(grid, skill_tree, SkillBranch::Swarm, "SWARM", Color::srgb(1.0, 0.5, 0.2));

                    // Adaptation branch
                    spawn_branch(grid, skill_tree, SkillBranch::Adaptation, "ADAPTATION", Color::srgb(0.8, 0.4, 0.8));

                    // Stealth branch
                    spawn_branch(grid, skill_tree, SkillBranch::Stealth, "STEALTH", Color::srgb(0.3, 0.3, 0.5));

                    // Assimilation branch
                    spawn_branch(grid, skill_tree, SkillBranch::Assimilation, "ASSIMILATION", Color::srgb(0.7, 0.2, 0.3));
                });

            // Info panel at bottom
            parent.spawn((
                Text::new("Select a skill to view details. Press ENTER or click to unlock."),
                TextFont { font_size: 16.0, ..default() },
                TextColor(Color::srgb(0.6, 0.6, 0.6)),
                SkillInfoPanel,
                Node { margin: UiRect::top(Val::Px(20.0)), ..default() },
            ));

            // Controls hint
            parent.spawn((
                Text::new("[T/ESC] Close  [1-5] Quick Unlock  [Click] Select  [ENTER] Unlock"),
                TextFont { font_size: 14.0, ..default() },
                TextColor(Color::srgb(0.4, 0.4, 0.4)),
                Node { margin: UiRect::top(Val::Px(10.0)), ..default() },
            ));
        });
}

fn spawn_branch(
    parent: &mut ChildSpawnerCommands,
    skill_tree: &SkillTree,
    branch: SkillBranch,
    label: &str,
    color: Color,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        })
        .with_children(|col| {
            // Branch label
            col.spawn((
                Text::new(label),
                TextFont { font_size: 18.0, ..default() },
                TextColor(color),
                Node { margin: UiRect::bottom(Val::Px(15.0)), ..default() },
            ));

            // Get skills for this branch, sorted by tier
            let mut branch_skills: Vec<_> = skill_tree.skills.values()
                .filter(|s| s.branch == branch)
                .collect();
            branch_skills.sort_by_key(|s| s.tier);

            for skill in branch_skills {
                let is_unlocked = skill_tree.is_unlocked(&skill.id);
                let can_unlock = skill_tree.can_unlock(&skill.id);

                let bg_color = if is_unlocked {
                    Color::srgb(0.2, 0.5, 0.2)  // Green for unlocked
                } else if can_unlock {
                    Color::srgb(0.3, 0.3, 0.4)  // Highlight for available
                } else {
                    Color::srgb(0.15, 0.15, 0.2)  // Dark for locked
                };

                let text_color = if is_unlocked {
                    Color::srgb(0.8, 1.0, 0.8)
                } else if can_unlock {
                    Color::WHITE
                } else {
                    Color::srgb(0.5, 0.5, 0.5)
                };

                col.spawn((
                    Node {
                        width: Val::Px(140.0),
                        height: Val::Px(55.0),
                        margin: UiRect::vertical(Val::Px(4.0)),
                        padding: UiRect::all(Val::Px(5.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        flex_direction: FlexDirection::Column,
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(bg_color),
                    BorderColor::all(if can_unlock && !is_unlocked { color } else { Color::srgb(0.2, 0.2, 0.2) }),
                    SkillNode(skill.id.clone()),
                    Button,
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new(&skill.name),
                        TextFont { font_size: 12.0, ..default() },
                        TextColor(text_color),
                    ));

                    let status = if is_unlocked {
                        "[OK]".to_string()
                    } else {
                        format!("{:.0} D", skill.cost.data)
                    };

                    btn.spawn((
                        Text::new(status),
                        TextFont { font_size: 10.0, ..default() },
                        TextColor(Color::srgb(0.6, 0.6, 0.6)),
                    ));
                });
            }
        });
}

fn cleanup_skill_tree_ui(
    mut commands: Commands,
    query: Query<Entity, With<SkillTreeUI>>,
) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
    commands.remove_resource::<SelectedSkill>();
    commands.remove_resource::<RebuildSkillTree>();
}

fn update_skill_tree_ui(
    game_data: Res<crate::resources::GameData>,
    mut data_query: Query<&mut Text, With<DataDisplay>>,
) {
    for mut text in &mut data_query {
        **text = format!("Data: {:.0}", game_data.resources.data);
    }
}

fn check_rebuild(
    mut commands: Commands,
    rebuild: Option<Res<RebuildSkillTree>>,
    skill_tree: Res<SkillTree>,
    ui_query: Query<Entity, With<SkillTreeUI>>,
) {
    if rebuild.is_some() {
        // Despawn old UI
        for entity in &ui_query {
            commands.entity(entity).despawn();
        }

        // Spawn new UI
        spawn_skill_tree_panel(&mut commands, &skill_tree);

        // Remove rebuild marker
        commands.remove_resource::<RebuildSkillTree>();
    }
}

fn handle_skill_selection(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut game_data: ResMut<crate::resources::GameData>,
    mut skill_tree: ResMut<SkillTree>,
    skill_buttons: Query<(&Interaction, &SkillNode), Changed<Interaction>>,
    mut selected: ResMut<SelectedSkill>,
    mut info_query: Query<&mut Text, With<SkillInfoPanel>>,
) {
    // Handle button clicks
    for (interaction, skill_node) in &skill_buttons {
        if *interaction == Interaction::Pressed {
            let skill_id = skill_node.0.clone();

            // Check if we should unlock or just select
            if let Some(skill) = skill_tree.skills.get(&skill_id).cloned() {
                let can_unlock = skill_tree.can_unlock(&skill.id);
                let is_unlocked = skill_tree.is_unlocked(&skill.id);

                // Update info panel
                for mut text in &mut info_query {
                    let status = if is_unlocked {
                        "UNLOCKED"
                    } else if can_unlock {
                        "Available - Click again or press ENTER to unlock"
                    } else {
                        "Locked - Unlock prerequisites first"
                    };

                    **text = format!(
                        "{}: {} | {} | Cost: {:.0} Data",
                        skill.name, skill.description, status, skill.cost.data
                    );
                }

                // If already selected and can unlock, do it
                if selected.0.as_ref() == Some(&skill_id) && can_unlock && !is_unlocked {
                    if game_data.resources.data >= skill.cost.data {
                        game_data.resources.data -= skill.cost.data;
                        skill_tree.unlock(&skill.id);
                        commands.insert_resource(RebuildSkillTree);
                    }
                }

                selected.0 = Some(skill_id);
            }
        }
    }

    // Handle Enter to unlock selected skill
    if keyboard.just_pressed(KeyCode::Enter) || keyboard.just_pressed(KeyCode::NumpadEnter) {
        if let Some(ref skill_id) = selected.0 {
            if let Some(skill) = skill_tree.skills.get(skill_id).cloned() {
                if skill_tree.can_unlock(&skill.id) && !skill_tree.is_unlocked(&skill.id) {
                    if game_data.resources.data >= skill.cost.data {
                        game_data.resources.data -= skill.cost.data;
                        skill_tree.unlock(&skill.id);
                        commands.insert_resource(RebuildSkillTree);
                    }
                }
            }
        }
    }

    // Quick unlock via number keys (1-9 for visible skills)
    let skill_keys = [
        (KeyCode::Digit1, "eff_1"),
        (KeyCode::Digit2, "eff_2"),
        (KeyCode::Digit3, "rep_1"),
        (KeyCode::Digit4, "rep_2"),
        (KeyCode::Digit5, "swarm_1"),
        (KeyCode::Digit6, "swarm_2"),
        (KeyCode::Digit7, "adapt_1"),
        (KeyCode::Digit8, "adapt_2"),
    ];

    for (key, skill_id) in skill_keys {
        if keyboard.just_pressed(key) {
            if let Some(skill) = skill_tree.skills.get(skill_id).cloned() {
                if skill_tree.can_unlock(&skill.id) && !skill_tree.is_unlocked(&skill.id) {
                    if game_data.resources.data >= skill.cost.data {
                        game_data.resources.data -= skill.cost.data;
                        skill_tree.unlock(&skill.id);
                        commands.insert_resource(RebuildSkillTree);
                    }
                }
            }
        }
    }
}
