#![allow(dead_code)]  // Placeholder code for future use

use bevy::prelude::*;

/// Marks an entity as being in active combat
#[derive(Component, Debug, Clone)]
pub struct InCombat;

/// Target for attacks
#[derive(Component, Debug, Clone)]
pub struct Target(pub Entity);

/// Marks an entity as an enemy
#[derive(Component, Debug, Clone)]
pub struct Enemy;

/// Enemy type classification
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyType {
    Organic,
    Mechanical,
    Advanced,
}

/// Defense rating (damage reduction)
#[derive(Component, Debug, Clone)]
pub struct Defense(pub f32);

/// Marks entity as targetable
#[derive(Component, Debug, Clone)]
pub struct Targetable;
