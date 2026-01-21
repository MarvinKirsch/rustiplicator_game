# Replicator Swarm - Game Design Document

## Core Concept
Play as a self-replicating machine swarm (inspired by Stargate Replicators / DSP Darkfog).
Goal: Consume, replicate, expand, overcome all resistance.

**Core Vision:**
- Units should NOT be directly controlled - they follow their own AI/behavior
- Player influences through unit composition and skill tree choices
- Game cycle: design swarm -> fight waves -> die eventually -> restart slightly stronger
- Slow start, massive endgame (from a few units to a massive swarm)
- Visual style: Pixel art with decent resolution

---

## Current State (Phase 3 - Meta Progression)

### What's Working
- 6 unit types with distinct behaviors (boid flocking + role-based AI)
- 9 enemy types (metal, biomass, energy variants)
- Physical resource drops that harvesters collect
- Skill tree with 6 branches and 14 skills
- Wave-based combat with auto-start
- Game pauses when skill tree is open
- Wave completion rewards (Data + Energy + optional HP regen)
- **Meta progression** - Legacy Points earned each run, spent on permanent upgrades

### Immediate Priorities
1. **Strategic depth** - Choices should matter more
2. **Tank wave solutions** - Currently feels unbeatable late game
3. **Wave system rethink** - Consider alternatives to endless waves

---

## Architecture

### Tech Stack
- **Bevy 0.18**: Game engine, ECS architecture, rendering
- **Rust Edition 2024**: Modern Rust throughout

### File Structure
```
src/
  main.rs              - Entry point
  game/mod.rs          - GamePlugin, states
  components/units.rs  - UnitType enum
  resources/
    game_data.rs       - GameData (resources, units, stats)
    skill_tree.rs      - SkillTree, skills, modifiers
  systems/
    wave.rs            - Main game logic (combat, AI, spawning)
    replication.rs     - Unit production queue
    resource_tick.rs   - Passive resource generation
  ui/
    hud.rs             - HUD and keyboard input
    skill_tree.rs      - Skill tree overlay
```

---

## Game Systems

### Resources
| Resource | Source | Use |
|----------|--------|-----|
| Metal | Metal enemies, drops | Basic unit construction |
| Energy | Passive gen, wave rewards | Powers all operations |
| Biomass | Biomass enemies | Advanced units (future) |
| Data | Wave completion | Skill tree unlocks |

### Player Units

**Tier 1 - Basic** (Metal + Energy only)
| Unit | HP | Dmg | Speed | Cost | Behavior |
|------|-----|-----|-------|------|----------|
| Harvester | 20 | 0 | 45 | 10M 5E | Collects drops, avoids enemies |
| Scout | 15 | 2 | 90 | 8M 5E | Patrols perimeter, hit-and-run |
| Drone | 45 | 5 | 70 | 12M 8E | Hunts enemies + resources, self-replicates |

**Tier 2 - Specialized** (Metal + Energy)
| Unit | HP | Dmg | Speed | Cost | Behavior |
|------|-----|-----|-------|------|----------|
| Warrior | 60 | 12 | 50 | 20M 15E | Intercepts closest enemies to core |
| Converter | 80 | 8 aura | 15 | 25M 15E | Stays near core, damage aura |
| Guardian | 70 | 8 | 35 | 30M 20E | Patrols, protects harvesters |

### Enemy Types

**Metal Enemies** (Drop Metal)
- Soldier, Scout, Squad, Tank

**Biomass Enemies** (Drop Biomass)
- Blob, Swarmling, BioTank

**Energy Enemies** (Drop Energy)
- PowerNode (stationary), EnergyDrone (mobile)

### Skill Tree (6 Branches, 14 Skills)

| Branch | Skills | Focus |
|--------|--------|-------|
| Efficiency | Efficient Harvesting, Optimized Conversion, Core Regeneration | Resource gathering, cost reduction, sustain |
| Replication | Rapid Assembly, Batch Production, Mass Production | Faster/more unit production |
| Swarm | Strength in Numbers, Hive Resilience | Damage scaling with unit count, HP |
| Adaptation | Reinforced Plating, Combat Reflexes | HP and speed bonuses |
| Stealth | Ambush Tactics, Predator Instincts | Damage increases |
| Assimilation | Resource Extraction, Tech Salvage | More drops and data |

### Meta Progression (Legacy System)

**Legacy Points (LP)**
- Earned at end of each run: `wave^2 + kills/5`
- Example: Wave 5 with 50 kills = 25 + 10 = 35 LP
- Persist across runs, spent on permanent upgrades

**Permanent Upgrades** (cost scales: 10, 25, 50, 100, 200...)
| Key | Upgrade | Effect per Level |
|-----|---------|------------------|
| 1 | Starting Metal | +10 metal |
| 2 | Starting Energy | +10 energy |
| 3 | Core HP | +10 max HP |
| 4 | Starting Harvesters | +1 harvester |
| 5 | Starting Drones | +1 drone |
| 6 | Unit Damage | +5% damage |
| 7 | Unit HP | +5% HP |
| 8 | Resource Gain | +5% resource collection |

**When Game Over:**
- LP automatically awarded
- Press 1-8 to buy upgrades
- Press R to restart with bonuses

---

## Controls

**During Gameplay:**
- **[H/S/D/W/C/G]** - Queue Harvester/Scout/Drone/Warrior/Converter/Guardian
- **[T]** - Open skill tree (game pauses)
- **[ESC]** - Close skill tree

**When Game Over:**
- **[1-8]** - Purchase permanent upgrades with LP
- **[R]** - Restart with meta bonuses

---

## Future Goals

### Gameplay
- Alternative to wave system (exploration? conquest map?)
- More unit types (Tier 3: Assimilator, Swarm Lord, Siege Form)
- Advanced enemies (Asgard Guardian, Ancient Sentinel)
- Unit behavior customization via skill tree
- Balance improvements for tank waves

### Polish
- Sound effects
- Visual effects (skill unlocks, combat)
- Different unit shapes (not just squares)
- Save/load game state

### Expansion Ideas
- Bio Swarm race (Tyranid-style organic variant)
- Multiplayer

---

## Technical Notes

**NixOS Setup:**
```bash
nix develop -c cargo run
```

**Bevy 0.18 Notes:**
- Events use `Message` trait
- WindowResolution takes u32
- `commands.get_entity()` returns Result

---

## Development Log

### Session 7 - Meta Progression
- Added Legacy Points system (awarded on game over)
- LP formula: wave^2 + kills/5
- 8 permanent upgrades purchasable with LP
- Upgrades: starting resources, starting units, core HP, damage/HP/resource bonuses
- Meta bonuses stack with skill tree bonuses
- HUD shows LP, best wave, run count, active bonuses
- Game over screen shows upgrade options (1-8 keys)
- Skill tree resets each run, meta upgrades persist

### Session 6 - Game Pause and Skill Tree Expansion
- Game now pauses when skill tree is open
- Added Stealth branch (Ambush Tactics, Predator Instincts)
- Added Assimilation branch (Resource Extraction, Tech Salvage)
- Added Tier 3 skills (Core Regeneration, Mass Production)
- UnitDamage modifier now affects combat
- ResourceDropBonus increases loot from kills
- DataBonus increases wave completion rewards
- CoreRegeneration heals core between waves

### Session 5 - Balance and Energy Enemies
- Harvester speed buffed, now avoids enemies
- Drone HP buffed, cost reduced, hunts resources too
- Converter aura buffed significantly
- Added Scout unit (fast recon, hit-and-run)
- Added PowerNode and EnergyDrone enemies
- Wave completion now shows notification with rewards

### Session 4 - Skill Modifiers and Biomass Enemies
- All skill modifiers now affect gameplay
- Added Blob, Swarmling, BioTank enemies
- Balance pass on enemy progression

### Session 3 - Behavior Improvements
- Unit behavior overhaul (harvesters don't attack, etc.)
- Drone self-replication system
- Continuous auto-waves
- Player units have center dot for identification

### Session 2 - Polish
- Bevy 0.17 -> 0.18 upgrade
- Health bars on all units
- Skill tree UI
- Swarm groups (4 clusters instead of one blob)
- Resource drop system

### Session 1 - Core MVP
- Basic game loop with waves
- 5 unit types with boid behavior
- 4 enemy types
- Resource system
- Win/lose conditions
