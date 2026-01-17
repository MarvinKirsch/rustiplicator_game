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

#### Resource Types
| Resource | Source | Use |
|----------|--------|-----|
| Biomass | Biomass enemies, harvested from tanks | Advanced units, upgrades |
| Metal | Metal enemies, structures | Basic unit construction |
| Energy | Passive generation, energy enemies | Powers all operations |
| Rare Elements | Advanced tech enemies | Upgrades, special units |
| Data | Assimilated tech | Skill tree unlocks |

#### Resource Rework (Phase 2)

**Core Changes:**
- Low-tier units (Harvester, Scout, Drone) cost only Metal + Energy
- Biomass is a mid/late-game resource for advanced units
- Resources DROP as physical items when enemies die
- Harvester units GATHER dropped resources and bring them to core

**Resource Drop System:**
- Enemies drop resources on death as collectible items
- Resource drops have physics and can be picked up
- Harvesters actively seek and collect resource drops
- Resources expire after ~30 seconds if not collected
- Drop amounts scale with enemy tier

**Harvester Behavior:**
- Primary job: collect resource drops
- Orbits base when no resources available
- Pathfinds to nearest resource drop
- Returns to core to deposit
- Can carry limited amount before needing to return

**Biomass Sources:**
- Biomass-type enemies (new): Organic creatures that drop biomass
- Tank enemies: Drop metal AND biomass (they absorbed organic matter)
- Biomass converter unit: Converts excess metal to biomass over time

### 2. Unit Types (Replicator Variants)

**Tier 1 - Basic** (Cost: Metal + Energy only)
- `Harvester` - Collects resource drops, returns to core to deposit
- `Scout` - Fast reconnaissance, minimal combat, reveals enemy waves early
- `Drone` - Basic combat unit, swarms enemies

**Tier 2 - Specialized** (Cost: Metal + Energy + some Biomass)
- `Warrior` - Heavy combat, high HP, absorbs damage
- `Converter` - **NEW** Converts excess metal to biomass over time (stationary near core)
- `Infiltrator` - Stealth, sabotage, can disable enemy abilities
- `Guardian` - **NEW** Defensive unit, protects harvesters and core

**Tier 3 - Advanced** (Cost: Metal + Energy + Biomass + Rare Elements)
- `Assimilator` - Captures enemy tech/units, gains their abilities temporarily
- `Swarm Lord` - Buffs nearby units (+damage, +speed in radius)
- `Siege Form` - Anti-structure specialist, massive damage but slow
- `Reaper` - **NEW** Executes low-health enemies, bonus resource drops

**Core Units**
- `Replication Node` - Produces units, must protect (future expansion)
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

**Biomass Enemies** (Drop Biomass)
- `Organic Blob` - Slow, high HP, drops lots of biomass
- `Swarm Hive` - Spawns small creatures, each drops small biomass
- `Bio-Tank` - Organic tank variant, drops biomass + metal

**Metal Enemies** (Drop Metal)
- `Basic Defender` - Standard enemy, drops metal
- `Scout Drone` - Fast, drops small metal
- `Tank` - Heavy armor, drops metal + biomass (absorbed organics)
- `Mech Swarm` - Groups of small mechs, each drops metal

**Energy Enemies** (Drop Energy cells)
- `Power Node` - Stationary, drops energy when destroyed
- `Energy Drone` - Mobile energy source

**Advanced Enemies** (Drop Rare Elements + Data)
- `Asgard Guardian` - Counter-replicator tech, boss-tier
- `Ancient Sentinel` - Requires specific strategies
- `Tech Assimilator` - Steals your upgrades temporarily

**Environmental Hazards**
- Black holes, radiation zones
- Require adaptation skills to survive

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

---

## Implementation Progress

### Session 1 - Core MVP

**Core Game Loop:**
- Resource accumulation (biomass, metal, energy, data)
- Unit production via replication queue (H/D/W/C/G keys)
- Wave-based combat (waves auto-start every 3 seconds)
- Core health and game over condition (R to restart)
- HUD showing resources, unit counts, wave status

**Player Swarm Units (Boid Behavior):**

Units flock together using boid algorithm (cohesion, separation, alignment).
Each unit type has role-based movement combined with flocking.

| Unit | Color | Health | Damage | Speed | Size | Behavior |
|------|-------|--------|--------|-------|------|----------|
| Harvester | Green | 20 | 0 | 25 | 10 | Seeks resource drops, collects them (no attack) |
| Drone | Blue | 30 | 5 | 70 | 10 | Chases enemies, collects nearby resources, self-replicates |
| Warrior | Red | 60 | 12 | 50 | 10 | Intercepts enemies closest to core (combat focused) |
| Converter | Orange-gold | 80 | 0 (3 aura) | 15 | 16 | Stays near core, damage aura only, converts biomass->metal |
| Guardian | Purple | 70 | 8 | 35 | 12 | Patrols between core and harvesters, intercepts threats |

All player units have a dark center dot for easy identification.

Boid parameters (current tuning):
- Cohesion: 0.1 (low - units spread out)
- Separation: 1.5 (high - avoid crowding)
- Alignment: 0.2 (medium - move in same direction)
- Boid radius: 80 units
- Separation radius: 25 units

**Enemy Types (Human-Inspired):**

Enemies move in formation toward core, don't overlap (separation/hitboxes).

| Type | Color | Health | Damage | Speed | Size | Special |
|------|-------|--------|--------|-------|------|---------|
| Soldier | Orange | 20 * scale | 3 * scale | 40 | 12 | Standard infantry, direct approach |
| Scout | Yellow | 10 * scale | 2 * scale | 80 | 8 | Fast recon, dodges player units while rushing core |
| Tank | Dark Red | 80 * scale | 12 * scale | 15 | 22 | Armored vehicle, shoots projectiles at player units |
| Squad | Pink | 8 * scale | 1.5 * scale | 55 | 6 | Group of soldiers, spawns in groups of 4-8 |

Wave scaling: `scale = 1.0 + wave_number * 0.15`

Enemy progression by wave:
- Waves 1-2: Soldier only
- Waves 3-4: Soldier + Scout
- Waves 5-6: Soldier + Scout + Squad
- Waves 7+: All types including Tank

**Tank Projectiles:**
- Red color, 6x6 size
- Damage: Tank's damage stat
- Speed: 150 units/sec
- Fire rate: Every 2.5 seconds
- Targets nearest player unit

**Combat:**
- Contact damage between units
- Player units deal 10% of damage per tick on contact
- Enemies deal 5% of damage per tick on contact
- Killing enemies rewards biomass + metal
- Enemies reaching core deal 2x their damage to it

### Session 2 - Polish and Phase 2 Prep

**Completed:**
- [x] Updated Bevy from 0.17 to 0.18
- [x] Fixed player unit jitter with velocity smoothing (lerp)
- [x] Added health bars to player units (green, scales with HP)
- [x] Added health bars to enemy units (red, scales with HP)
- [x] Added core health bar (large, centered)
- [x] Cleaned up compiler warnings (0 warnings now)
- [x] Skill tree UI implementation ([T] to open, click/Enter to unlock)
- [x] Swarm groups - units now form 4 separate clusters instead of one big bunch

**Swarm Groups System:**
- Units are assigned to 1 of 4 swarm groups when spawned (round-robin)
- Each group spawns at a different angle offset (0, 90, 180, 270 degrees)
- Boid flocking only occurs within the same group
- Inter-group separation pushes groups apart
- Result: Multiple distinct clusters of units instead of one blob

**Skill Tree:**
- Press [T] to open skill tree overlay
- 3 branches implemented: Efficiency, Replication, Swarm
- Click a skill to select, click again or press Enter to unlock
- Number keys [1-5] for quick unlock
- Uses Data resource as currency (earned from wave completion)
- ESC or T to close

**Resource Cost Rework:**
- Tier 1 units (Harvester, Drone) now cost Metal + Energy only
- Tier 2 units (Warrior, Converter) cost Metal + Energy + Biomass (or just M+E for Converter)
- Biomass is now a mid-game resource, not starter resource

| Unit | Metal | Energy | Biomass | Key |
|------|-------|--------|---------|-----|
| Harvester | 10 | 5 | 0 | [H] |
| Drone | 15 | 10 | 0 | [D] |
| Warrior | 20 | 15 | 0 | [W] |
| Converter | 25 | 15 | 0 | [C] |
| Guardian | 30 | 20 | 0 | [G] |

**Converter Unit:**
- Tier 2 support unit that converts Biomass to Metal
- **Tanky**: 80 HP (most durable unit)
- **Large**: Size 16 (bigger than other units at 10)
- **Defensive aura**: Deals 3 DPS to enemies within radius 50 (scales with distance)
- Stays very close to core (orbits at 30-50 range)
- Converts 8 biomass/sec to 2 metal/sec per converter (4:1 ratio)
- Only converts when biomass > 20 (doesn't drain everything)
- Color: Orange-gold
- Does not attack directly, relies on damage aura

**Resource Drop System (Implemented):**
- [x] Enemies drop physical resource items on death (Metal + Biomass)
- [x] Drops appear as colored squares (green=biomass, silver=metal)
- [x] Drops expire after 30 seconds if not collected
- [x] Harvesters actively seek nearest drop instead of just orbiting
- [x] Harvesters collect drops within radius 30
- [x] Resources no longer gained directly from kills - must be collected

**Guardian Unit (Implemented):**
- [x] Defensive Tier 2 unit
- [x] 70 HP, 8 damage, speed 35, size 12
- [x] Purple color
- [x] Patrols between core (60) and outer area (120)
- [x] During combat, intercepts enemies closest to core
- [x] Cost: 30 metal, 20 energy

**In Progress:**
- [ ] Apply skill tree modifiers to gameplay
- [ ] More enemy variety (biomass enemies)

### Session 3 - Behavior Improvements

**Unit Behavior Overhaul:**
- [x] Harvesters no longer attack (damage = 0), only collect resources
- [x] Converters stay very close to core, no direct attack, only damage aura
- [x] Drones can pick up nearby resources (radius 20) and self-replicate when they collect enough (15 metal + 10 energy)
- [x] Warriors focus purely on combat, intercepting enemies closest to core

**Drone Self-Replication:**
- Drones collect metal and energy when close to resource drops
- When a drone has 15+ metal and 10+ energy, it spawns a new drone
- New drone spawns near the parent drone
- Creates exponential growth potential during extended combat

**Continuous Waves:**
- [x] Waves now auto-start after 3 second cooldown
- [x] No manual SPACE key needed
- [x] Creates constant pressure gameplay

**Visual Improvements:**
- [x] All player units now have a dark center dot for easy identification
- [x] Helps distinguish player units from enemies at a glance

**Enemy Type Rename (Human-Inspired):**
- [x] Basic -> Soldier (standard infantry)
- [x] Swarm -> Squad (group of soldiers)
- [x] Scout and Tank remain the same
- Future: Higher tier enemies can be alien/advanced

**HUD Updates:**
- [x] Removed SPACE reference (waves are automatic)
- [x] Added R for restart to controls display

### Session 4 - Skill Modifiers and Biomass Enemies

**Skill Tree Modifiers Now Active:**
- [x] HarvestSpeed: Increases harvester collection radius (25% per skill)
- [x] ReplicationSpeed: Faster unit production (20% per skill)
- [x] ReplicationCost: Reduced unit costs (15% per skill)
- [x] BatchSize: Produce multiple units at once
- [x] SwarmBonus: +1% damage per 10 units when skill unlocked

**Biomass Enemies (Organic, Green-Themed):**

| Type | Color | Health | Damage | Speed | Size | Behavior | Drops |
|------|-------|--------|--------|-------|------|----------|-------|
| Blob | Green | 40 * scale | 2 * scale | 20 | 18 | Slow, relentless | 15 biomass, 2 metal |
| Swarmling | Bright Green | 6 * scale | 1 * scale | 70 | 5 | Fast, spawns in groups 4-8 | 4 biomass, 0.5 metal |
| BioTank | Dark Green | 100 * scale | 8 * scale | 12 | 24 | Very slow, shoots projectiles | 25 biomass, 15 metal |

**Enemy Progression Updated:**
- Waves 1-2: Soldiers only
- Waves 2-3: Soldiers, Scouts, Blobs
- Waves 4-5: + Squads, Swarmlings
- Waves 6-7: + Tanks
- Waves 8+: All types including BioTanks

**Wave Balancing:**
- [x] BioTanks can now shoot (slower fire rate: 3s vs 2s for regular Tank)
- [x] Swarmlings spawn in groups of 4-8 like Squads
- [x] Blobs spawn in small groups of 1-2

### Known Issues / TODO

1. ~~**Player unit jitter**~~ - FIXED with velocity smoothing

2. ~~**No health bars**~~ - FIXED, added to all units and core

3. ~~**Wave balancing**~~ - IMPROVED with enemy variety and group spawning

4. ~~**Skill tree**~~ - IMPLEMENTED with Bevy UI

5. **Dioxus disabled** - GTK dependencies on NixOS caused issues. Using Bevy-only UI for now

6. ~~**Resource drops**~~ - IMPLEMENTED with harvester and drone collection

7. ~~**Apply skill modifiers**~~ - IMPLEMENTED for all modifier types

### Technical Notes

**NixOS Setup:**
Using `flake.nix` for development environment. Run with:
```bash
nix develop -c cargo run
```

**Bevy 0.17 Changes:**
- Events use `Message` trait instead of `Event`
- WindowResolution takes u32 not f32
- `commands.get_entity()` returns Result not Option

**File Structure:**
- `src/systems/wave.rs` - Main game logic (combat, spawning, behaviors)
- `src/systems/replication.rs` - Unit production queue
- `src/systems/resource_tick.rs` - Passive resource generation
- `src/ui/hud.rs` - HUD display and keyboard input
- `src/game/state.rs` - GameState enum

### Ideas for Next Session

- Different visual shapes per unit type (not just squares)
- Sound effects for combat/shooting
- Wave completion rewards displayed on screen
- Visual effects for skill tree unlocks
- More skill tree nodes (Adaptation, Stealth branches)
- Energy enemies that drop energy
- Advanced enemies (Asgard, Ancient types)

### Settings to Add Later

- **Health bars toggle** - Option to show/hide health bars above units (currently always on)
- Visual effects intensity
- Sound volume controls
