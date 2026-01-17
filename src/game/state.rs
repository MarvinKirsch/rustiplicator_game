#![allow(dead_code)]  // Placeholder states for future use

use bevy::prelude::*;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum GameState {
    #[default]
    Playing,
    GameOver,
    Paused,
    Menu,
    SkillTree,
    Combat,
}
