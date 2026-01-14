# Replicator Swarm - Game Design Document

## Core Concept
Play as a self-replicating machine swarm (inspired by Stargate Replicators / DSP Darkfog).
Goal: Consume, replicate, expand, overcome all resistance.

## Architecture

### Tech Stack
- **Bevy**: Game engine, ECS architecture, rendering, audio
- **Dioxus**: UI overlays (skill tree, menus, HUD)
- **Rust Edition 2024**: Modern Rust throughout

### Integration Strategy
Bevy handles game simulation and rendering. Dioxus runs as a separate desktop window for complex UI
(skill tree, detailed stats) or we explore bevy_dioxus integration if mature enough.

---

## Core Systems

### 1. Resource System
| Resource | Source | Use |
|----------|--------|-----|
| Biomass | Organic targets | Basic replication |
| Metal | Structures, ships | Unit construction |
| Energy | Stars, reactors | Powers all operations |
| Rare Elements | Advanced tech | Upgrades, special units |
| Data | Assimilated tech | Skill tree unlocks |

### 2. Unit Types (Replicator Variants)

**Tier 1 - Basic**
- `Harvester` - Gathers resources, slow, defenseless
- `Scout` - Fast, reveals map, minimal combat
- `Drone` - Basic combat unit

**Tier 2 - Specialized**
- `Warrior` - Heavy combat, absorbs damage
- `Infiltrator` - Stealth, sabotage, converts units
- `Builder` - Creates structures, repairs

**Tier 3 - Advanced**
- `Assimilator` - Captures enemy tech/units
- `Swarm Lord` - Buffs nearby units
- `Siege Form` - Anti-structure specialist

**Core Units**
- `Replication Node` - Produces units, must protect
- `Hive Core` - Main base, game over if destroyed

### 3. Combat/Wave System

Idle-style attack waves:
1. Accumulate units during idle phase
2. Launch attack on target (planet, station, fleet)
3. Combat resolves (can be automated or watched)
4. Survivors return with loot
5. Unlock new targets as you conquer

### 4. Skill Tree Branches

```
                    [ORIGIN]
                       |
        +--------------+---------------+
        |              |               |
   [EFFICIENCY]   [REPLICATION]   [ADAPTATION]
        |              |               |
   [SWARM]       [ASSIMILATION]   [STEALTH]
        |              |               |
        +--------------+---------------+
                       |
                  [ASCENSION]
```

**Efficiency Branch**
- Resource conversion rates
- Reduced unit costs
- Passive income boosts

**Replication Branch**
- Faster unit production
- Batch production
- Auto-repair

**Adaptation Branch**
- Counter specific enemy types
- Resistance to weapons
- Environmental immunity

**Swarm Branch**
- Bonuses for unit counts
- Overwhelming tactics
- Sacrifice mechanics

**Assimilation Branch**
- Convert enemy units
- Steal technology
- Corrupt defenses

**Stealth Branch**
- Infiltration missions
- Sabotage abilities
- First-strike bonuses

**Ascension (End-game)**
- Transcend physical form
- Consume stars
- Reality manipulation

### 5. Enemy Types

**Organics**
- Humans, aliens with conventional weapons
- Weak individually, numerous

**Mechanical**
- AI defenses, drones
- Resistant to hacking

**Advanced**
- Asgard-like races with counter-replicator tech
- Boss encounters
- Require specific strategies

**Environmental**
- Black holes, radiation
- Require adaptation skills

### 6. Progression Loop

```
[Idle Accumulation] -> [Launch Wave] -> [Combat]
        ^                                   |
        |                                   v
   [Upgrade/Build] <- [Loot/Resources] <- [Victory]
        |
        v
   [Skill Tree] -> [Unlock New Targets]
```

---

## Module Structure

```
src/
  main.rs              - Entry point, app setup
  lib.rs               - Module exports

  game/
    mod.rs             - Game plugin
    state.rs           - Game states (Menu, Playing, Paused)

  components/
    mod.rs             - Component exports
    units.rs           - Unit components (Harvester, Drone, etc)
    resources.rs       - Resource components
    combat.rs          - Combat-related components

  resources/
    mod.rs             - Bevy Resources
    game_data.rs       - Persistent game state
    skill_tree.rs      - Skill tree state

  systems/
    mod.rs             - System exports
    replication.rs     - Unit production logic
    resource_tick.rs   - Idle resource accumulation
    combat.rs          - Combat resolution
    wave.rs            - Wave management
    ai.rs              - Enemy AI

  events/
    mod.rs             - Event definitions
    combat_events.rs   - Combat triggers
    ui_events.rs       - UI interactions

  ui/
    mod.rs             - Dioxus UI setup
    skill_tree.rs      - Skill tree UI
    hud.rs             - In-game HUD
    menu.rs            - Main menu

assets/
  sprites/             - Unit sprites, effects
  sounds/              - Audio
  data/
    skills.json        - Skill tree definitions
    units.json         - Unit stats
    enemies.json       - Enemy definitions
```

---

## MVP Features (Phase 1)

1. Basic resource accumulation (idle ticker) -- It would be more fun if its not just a ticker but it can be in the MVP 
2. Single unit type (Drone)
3. Simple attack target
4. Basic skill tree (3-5 nodes)
5. Win/lose conditions


## Thoughts after MVP
- I feel units should not be abled to be controlled they should have a simple brain / commandset that they follow
  but the player should be able to influence this, maybe after a skilltree upgrade or something
- It should feel like you are observing your swarm by your design does its own thing.
- Game cycle should be design swarm fight wave after wave / die eventually and restart slightly stronger. Continue.
- I want a slow start and a massive endgame. From a few units to a massive amount(does still depend on the visual style of the game)
- Visual style should be Pixelstyle Art, but with a decent resolution

## Combat/Wave Design Notes
- We are the aggressor (replicator swarm) - enemies are defenders
- Enemies should spawn around the edges in a circle, base in center
- Enemies should NOT attack until provoked (aggro system):
  - Only attack after we kill one of them, OR
  - Only attack when we get within sight range
- This makes us feel like the invading force
- Wave = group of defenders we encounter as we expand 


## Phase 2
- Lets improve on the resource gathering here. In general i think it would fit if its almost automatic 
- Multiple unit types
- Multiple targets
- Full skill tree
- Save/load


## Thoughts for expansion 
- Bio Swam based race. 
- Multiplayer 


## Phase 3
- Advanced combat visualization
- Sound effects
- Balancing pass
- Content expansion
