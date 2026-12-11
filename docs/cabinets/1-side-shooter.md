# Cabinet 1: STATIC TIDE (side-scrolling shooter)

The design that issues #7–#11 build. Terms are from [GLOSSARY.md](../../GLOSSARY.md);
the settled design is [DESIGN.md](../DESIGN.md). The user can override anything
here by commenting on issue #6.

**Where the numbers live.** Every number names its key.

- Keys starting `side_shooter.` go in `assets/tuning.ron`. The proposed section
  is at the end of this doc. Inside an enemy's own section, keys are written
  short: `skiff.speed` means `side_shooter.enemies.skiff.speed`.
- Scroll speeds, spawn times, spawn positions, which Power-up each Formation
  drops, terrain heights and Restart Points go in the Stage files
  (`assets/stages/1-1.ron` and `1-2.ron`). That is where the kit (#3) keeps the
  timeline.
- A Formation's size comes from its spawn entry in the Stage file. Its default
  is the enemy's `formation_size` key in `tuning.ron`.
- Sprite sizes are given here so the sprite files (#4) match. They live in the
  sprite files, not in tuning.

"STATIC TIDE" is the Cabinet's marquee name, settled in #34 (see DESIGN.md,
Naming).

## Premise

> A machine swarm called **the Static** is rolling in off the sea. The Hero
> takes the courier ship **Wren** out along the coast to find where it comes
> from, and follows it through a foundry carved into the cliffs to a shaft
> where the swarm pours straight up into the sky. The Wren banks up after it.

Stage 2 ends at the mouth of a vertical shaft, so the 1 → 2 Cabinet Transition
(the ship banks upward and the camera rotates) follows directly from the level
layout.

## What makes it feel good (the rules behind the numbers)

These rules matter more than any single number. When a tuning change breaks
one of them, the rule wins.

1. **You can always read the bullets.** Enemy bullets use one colour (Signal
   magenta) that nothing else in the palette uses except enemy weak points.
   They are round and have a white core. In Stage 1 no enemy bullet is faster
   than the Hero's base speed (100 px/s). In Stage 2 none is faster than the
   Hero at full Speed (140 px/s). Hero shots are long amber dashes, so the two
   can't be confused.
2. **You can always see the enemies.** Every enemy sprite has a 1 px Foam
   outline. Backgrounds and terrain never use Foam (see Palette), so an enemy
   stands out on any layer.
3. **Every threat is announced.** An aimed shot is preceded by a flash on the
   enemy (0.3–0.4 s). An enemy entering from behind shows a chevron on the
   left edge first. An Arc Gate flickers before it switches on. No enemy fires
   in its first 0.5 s on screen, and no aimed shot is ever fired backward at a
   Hero who has already passed the enemy.
4. **A small hitbox and a big ship.** The Hero's 16×10 sprite has a 4×4
   hitbox at the cockpit, so near misses feel like skill.
5. **Teach, test, twist.** Each new enemy first appears alone in a calm
   moment, then mixed with known ones, then in a variation that surprises.
6. **Waves breathe.** About 20–25 s of pressure, then 4–6 s of quiet. Restart
   Points sit in the quiet moments, never in the middle of a set piece.
7. **Power arrives steadily.** Power-ups are placed by hand in the timeline, so
   a player who clears Formations gets stronger roughly every 30 s. By the end
   of Stage 2 the Wren is a firework.
8. **A lost life hurts but doesn't wipe you out.** You lose one step of power,
   not everything, so you can still recover from a bad moment.
9. **Enemies live long enough to do their job.** Each enemy's HP comes from a
   time-to-kill target for its role at the power a player is expected to have
   when it appears (see Damage budget). Popcorn dies instantly. A gunner gets a
   shot off. A carrier gets to show its pattern.

## Screen

- 320×240. The shared HUD uses the top 12 px, so the play area is
  y ∈ [−120, +108] (origin at screen centre).
- The Hero is clamped inside the play area with a margin
  (`side_shooter.hero.edge_margin: 4.0`) px.
- The Cabinet draws the Undertow count itself as small icons at the bottom-left of
  the play area. This keeps the shared HUD untouched.
- **Controls hint (#231).** For the first 4 s of each Stage
  (`side_shooter.hint_seconds: 4.0`, counted from the Stage start, not after
  a lost life) one line of small text sits at the bottom centre of the play
  area: `A: FIRE   B: BOMB   A+B: UNDERTOW`. There is no other help screen,
  so this is where a new player learns the buttons. It is grey text, never
  Foam, so it can't be mistaken for anything that hurts.

## Palette

One Cabinet palette (#4), shared by both Stages. Index 0 is transparent.

| # | Name | Hex | Used for |
|---|---|---|---|
| 1 | Night | `#05051A` | backdrop (matches `CABINETS[0].backdrop`) |
| 2 | Slate | `#23305E` | far parallax, cliffs, terrain, wave strip shading |
| 3 | Sea | `#2E7A8C` | water, mid parallax, enemy hull fill |
| 4 | Spark | `#4DD9FF` | accent (matches `CABINETS[0].accent`), Hero canopy, Power-up rims |
| 5 | Foam | `#F4F4F0` | Hero body, **enemy outlines**, bullet cores, Power-up letters, text |
| 6 | Ember | `#FFB43C` | Hero shots, Hero engine, explosions |
| 7 | Signal | `#FF3C78` | **enemy bullets and enemy weak points only** |
| 8 | Rust | `#8A3A22` | Stage 2 terrain and machinery, Stage 2 enemy hull fill |

Rules that #4 builds and #11 checks in the screenshots:

- **Backgrounds and terrain use only Night, Slate, Sea and Rust.** Foam,
  Spark, Ember and Signal never appear there. The Stage 1 wave strip is Sea
  and Slate, with no Foam flecks.
- **Every enemy has a 1 px Foam outline** around a Sea or Rust hull, and a
  Signal eye or core. Because backgrounds never use Foam, an enemy reads
  against water, cliffs and terrain alike, even when its hull matches them.
- **The big ships are rim-lit instead (#134).** The Lamplighter and the
  Ferry are dark spacecraft: Slate plating, Rust armour, Night panel lines,
  lit ports and glowing nozzles. Their outline is Foam only where the light
  falls (top and front edges) and Sea on the shadow side. A full Foam
  outline round a big, light hull made them look like bath toys (the
  user, #12). They still read against every background: they are big, the
  Foam rim and the Signal core are on top, and Sea stands off Night and
  Slate.
- The Wren is the only sprite with a Foam *body* and an Ember engine, so it
  never reads as an enemy.

## Hero ship: the Wren

| Property | Value | Key |
|---|---|---|
| Sprite | 16×10, Foam body, Spark canopy, two-frame Ember engine flicker | (sprite file) |
| Hitbox vs bullets and enemies | 4×4 at the cockpit | `side_shooter.hero.hitbox: (4.0, 4.0)` |
| Hitbox vs terrain | 12×6, centred | `side_shooter.hero.terrain_hitbox: (12.0, 6.0)` |
| Base speed | 100 px/s, same in all 8 directions (diagonals normalised) | `side_shooter.hero.speed: 100.0` |
| Speed per Speed step | +20 px/s | `side_shooter.hero.speed_step: 20.0` |
| Start / respawn position | x = −110, y = 0 | `side_shooter.hero.start: (-110.0, 0.0)` |
| Entry | flies in from x = −176 over 1.0 s, with no control until it arrives | `side_shooter.hero.entry_from_x: -176.0`, `side_shooter.hero.entry_seconds: 1.0` |
| Invulnerability after respawn | 2.0 s, blinking (counted from the end of the entry) | `side_shooter.hero.respawn_invulnerable_seconds: 2.0` |
| Hit-stop on losing a life | 0.15 s freeze before the explosion | `side_shooter.hero.hit_stop_seconds: 0.15` |

The terrain hitbox is bigger than the bullet hitbox on purpose. The wings
shouldn't sink into a wall, but the tiny core is what makes dodging bullets
feel fair.

### A: fire (hold to auto-fire)

- Holding A fires 6.7 volleys/s (`side_shooter.shot.fire_interval: 0.15`;
  8 after #65, 10 before it).
  Tapping is never faster than holding, so nobody has to mash.
- Hero shots are 8×2 Ember dashes (`side_shooter.shot.size: (8.0, 2.0)`)
  moving at 360 px/s (`side_shooter.shot.speed: 360.0`), 1 damage each
  (`side_shooter.shot.damage: 1`). They despawn off screen.
- **Shot cap:** at most 96 Hero shots exist at once
  (`side_shooter.shot.max_on_screen: 96`). It is a safety valve and should
  never trigger in play. Full power fires 5.5 shots per volley on average
  (4 gun, plus 2 drone shots and a Tail shot every second volley). A forward
  shot lives at most about 0.9 s (from x = −156 to the right edge), so about
  40 shots are alive at once. If a volley *would* go over the cap, the whole volley is skipped,
  never part of it, so the pattern never looks broken.

### B: bomblets (hold to drop)

Ground bombs, on their own button (the user's decision on #231). They are
the Wren's answer to things on the floor: Barnacles, Casks, Spouts and
Bellbuoys.

- Holding B drops a bomblet every 0.5 s
  (`side_shooter.bomblet.drop_interval: 0.5`). Like the gun, it keeps its
  leftover time, so tapping is never faster than holding. The first one
  drops the moment B is pressed if the interval has passed.
- **Unlimited.** There is no count and no Power-up for bomblets.
- A bomblet is a 4×4 Ember pellet with a Foam core
  (`side_shooter.bomblet.size: (4.0, 4.0)`). It leaves the Wren's belly
  (8 px below its centre, `side_shooter.bomblet.drop_offset: (0.0, -8.0)`)
  moving forward at 50 px/s (`side_shooter.bomblet.launch: (50.0, 0.0)`)
  and falls under 320 px/s² of gravity (`side_shooter.bomblet.gravity:
  320.0`), so it arcs forward and down. Its path is the same every time
  (it does not take the Wren's own movement), so a player learns where it
  lands: dropped from the middle of the screen it hits the floor about 0.8 s
  later and 40 px ahead of where it was dropped *on screen*. The floor
  scrolls left meanwhile (about 25 px at Stage 2's 32 px/s), so measured
  along the ground it lands about 65 px ahead: a ground piece is hit by a
  bomblet dropped while it is still about 65 px in front of the Wren.
- It bursts on the first enemy or terrain it touches, and below the bottom
  of the play area it is removed. An enemy it touches takes 10 damage
  (`side_shooter.bomblet.damage: 10`), enough for a Barnacle, Spout, Cask or
  Bellbuoy in one hit. The burst also deals that damage once to every other
  enemy within 10 px of the impact (`side_shooter.bomblet.blast_radius:
  10.0`), so a bomblet that lands just short of a ground piece still counts.
  The burst is the kit's small explosion; it never hurts the Wren.
- Bomblets hit flying enemies too, and a closed Clam blocks them like
  any shot. Against the air they are a poor weapon (slow and falling away),
  and that is fine.
- Bomblets fall through enemy bullets; they don't cancel them.
- Bomblets are locked during the fly-in, like the gun and the Undertow.

### A+B: the Undertow (bomb)

A ring of force bursts out from the Wren and sweeps the screen.

- **Pressing A and B together** sets it off (the user's decision on #231;
  it was on B alone before). "Together" means the second of the two
  buttons goes down no more than 0.1 s after the first
  (`side_shooter.bomb.chord_window: 0.1`). So a player who is holding A to
  fire and then presses B gets a bomblet, not the Undertow; to set it off
  they press both at once. In practice a firing player lets go of A for
  a moment and presses both again; the hint line says `A+B` for that
  reason. The shot or bomblet that the first press of the
  pair already made stays; the ring swallows everything near it anyway.

- The ring grows from the Wren at 420 px/s
  (`side_shooter.bomb.ring_speed: 420.0`) until it reaches the screen edges.
- Every enemy bullet the ring touches is cancelled and turns into a 10-point
  spark (`side_shooter.score.bomb_cancel: 10`). This makes a bomb used in a
  dense moment feel like a payout instead of a loss.
- Every enemy it touches takes 12 damage once
  (`side_shooter.bomb.damage: 12`). That kills every small enemy: Skiff, Gull,
  Mote, Hook, Bellbuoy and Barnacle. Lamplighters, open Clams, Ferries and
  Arc Gate pylons survive but are hurt. A **closed Clam takes no damage**,
  because the shell blocks everything, but its bullets are still cancelled.
- The Wren is invulnerable for 1.0 s from the moment the Undertow is set off
  (`side_shooter.bomb.invulnerable_seconds: 1.0`). This makes the bomb a panic
  button that works.
- **Count:** start with 2 (`side_shooter.bomb.starting: 2`), hold at most 4
  (`side_shooter.bomb.max: 4`). Bomb Power-ups add 1. After a lost life the
  count is topped back up to `starting` if it was below it. Bombs carry from
  Stage 1 to Stage 2 with the other Power-ups.
- A+B does nothing while a ring is still on screen.

## Power-ups

### How they're earned

- Enemies that enter together are a **Formation**. Destroying every member of
  a Formation drops a Power-up where the last member died. If a member leaves
  the screen alive, that Formation can no longer be cleared.
- The Stage file chooses which Power-up each Formation drops, so the power
  curve is designed rather than random. A Formation with no Power-up gives a
  Formation bonus instead (see Scoring).
- A Ferry counts as a one-member Formation and always drops the Power-up its
  spawn entry names. **Skiffs a Ferry launches are not part of any Formation.**
  They never drop anything and give no Formation bonus.
- A Power-up appears where the last member died, clamped at least 16 px
  inside the play area (`side_shooter.power_up.edge_inset: 16.0`), so one
  killed at an edge or partly off screen can still be collected.
- A Power-up drifts left at 30 px/s (`side_shooter.power_up.drift_speed: 30.0`)
  and bobs 3 px (`side_shooter.power_up.bob_amplitude: 3.0`) with a 1.2 s
  period (`side_shooter.power_up.bob_period: 1.2`). It stays until it scrolls
  off screen.
- It is a 10×10 capsule (`side_shooter.power_up.size: (10.0, 10.0)`) with a
  Spark rim and a Foam letter, so you can tell what it is before you commit to
  grabbing it. It is collected when it overlaps a 14×14 box around the Wren
  (`side_shooter.power_up.pickup_box: (14.0, 14.0)`). The box is generous on
  purpose: grabbing a Power-up should never feel fiddly.
- Picking up a Power-up that is already at its maximum gives a 1,000-point
  medal instead (`side_shooter.score.maxed_power_up: 1000`).

### The six Power-ups

| Letter | Name | Effect | Max | Key(s) |
|---|---|---|---|---|
| **G** | Gun | Raises the gun level by 1 (see below). | level 4 | `side_shooter.power_up.gun_max: 4` |
| **D** | Drone | Adds an 8×8 drone 14 px above the Wren, and a second one 14 px below. A drone fires one forward shot with every second volley (`side_shooter.shot.drone_every: 2`; every volley before #65). It **absorbs enemy bullets** that touch it, but enemy bodies pass through it. Drones can't be destroyed and ignore terrain. | 2 | `side_shooter.power_up.drone_max: 2`, `side_shooter.power_up.drone_offset: 14.0` |
| **T** | Tail | A rear shot fires straight backward with every second volley (4/s). Pays off against Hooks and Stage 2 threats from behind. | 1 | `side_shooter.shot.tail_every: 2` |
| **S** | Speed | +1 speed step (+20 px/s). | 2 steps (140 px/s) | `side_shooter.power_up.speed_max: 2` |
| **W** | Ward | A shield that absorbs one hit from a bullet, an enemy or terrain. On absorbing a hit it flashes and gives 1.0 s of invulnerability. If the hit was terrain, it also pushes the Wren 8 px away from it. | 1 | `side_shooter.power_up.ward_invulnerable_seconds: 1.0`, `side_shooter.power_up.ward_push: 8.0` |
| **B** | Bomb | +1 Undertow. | 4 bombs | `side_shooter.bomb.max` |

### Gun levels

| Level | Volley | Feel |
|---|---|---|
| 1 | One shot straight ahead. | A pea-shooter. You have to aim. |
| 2 | Two parallel shots, 6 px apart (`side_shooter.shot.twin_spacing: 6.0`). | Twice the damage, a wider lane. |
| 3 | Level 2, plus two shots angled ±10° (`side_shooter.shot.spread_degrees: 10.0`). | Covers the screen ahead. Big targets take the extra shots too. |
| 4 | The parallel shots become **lances**: 12×3 (`side_shooter.shot.lance_size: (12.0, 3.0)`), 2 damage (`side_shooter.shot.lance_damage: 2`). Angled shots as level 3. | Big enemies melt. The payoff level. |

### Damage budget

Damage per second (DPS) at 6.7 volleys/s (#97). "Narrow" is a small target lined up
dead ahead: only the parallel shots hit it. "Large" is a target 32 px or more
tall within about 90 px: the angled shots and both drones hit it too.

| Power | Narrow DPS | Large DPS | Before #97 | Before #65 |
|---|---|---|---|---|
| Gun 1 | 6.7 | 6.7 | 8 / 8 | 10 / 10 |
| Gun 2 | 13.3 | 13.3 | 16 / 16 | 20 / 20 |
| Gun 3 | 13.3 | 26.7 | 16 / 32 | 20 / 40 |
| Gun 4 | 26.7 | 40 | 32 / 48 | 40 / 60 |
| each Drone | +0 | +3.3 | +0 / +4 | +0 / +10 |

**Why it is lower (#65).** The playtest found the firing "a little much",
making the Cabinet too easy. The gun fires 20% slower at every level, and
drones fire on every second volley, so each drone adds 60% less. Full power
drops from 40 narrow / 80 large to 32 / 56, which is 20% and 30% less. Typical
power (gun 3 + 1 drone) drops from 20 / 50 to 16 / 36. Every Power-up still
adds a visible step: gun 2 doubles gun 1, gun 3 doubles large targets, and gun
4 doubles narrow ones.

**Why it is lower again (#97).** A second playtest said the rate of fire
still made Cabinets 1 and 2 "a touch too easy". The gun fires another 20%
slower (0.125 s to 0.15 s between volleys), so every DPS above is 17% lower.
Ferry HP and Clam HP drop by the same factor, so those two time-to-kill
targets are unchanged. Every other enemy now takes about 20% longer to kill,
on purpose.

Expected power when each enemy role first matters ("perfect" means every
Formation cleared and no life lost; "typical" means one or two Formations
missed and one life lost):

| When | Perfect | Typical |
|---|---|---|
| Stage 1, 0:34 (first Lamplighter) | Gun 2 + 1 Drone: narrow 13.3, large 16.7 | Gun 2: narrow 13.3, large 13.3 |
| Stage 1, 0:56 (first Ferry) | Gun 3 + 1 Drone: narrow 13.3, large 30 | Gun 2 + 1 Drone: narrow 13.3, large 16.7 |
| Stage 1, 1:33 (finale Ferry) | Gun 3 + 2 Drones: narrow 13.3, large 33.3 | Gun 3 + 1 Drone: narrow 13.3, large 30 |
| Stage 2 | Gun 4 + 2 Drones: narrow 26.7, large 46.7 | Gun 3 + 1 Drone: narrow 13.3, large 30 |

Time-to-kill targets by role, and the HP that follows from them:

| Role | Enemies | Target | HP | Check |
|---|---|---|---|---|
| Popcorn | Skiff, Gull, Mote, Hook | about 0.3 s even at gun 1 | 1, 1, 1, 2 | Hook: 0.3 s at gun 1 |
| Small hazard | Bellbuoy, Barnacle | about 0.75 s at typical power (0.5 s before #97) | 10 each | 0.75 s at narrow 13.3; 1.5 s at gun 1; one Undertow kills it |
| Gunner | Lamplighter | about 2.5 s, so it gets two shots off | 36 | 2.7 s at narrow 13.3 (typical in both Stages), 1.35 s at gun 4 |
| Timing lock | Clam | dies inside one 1.0 s opening at typical power | 12 (14 before #97, 16 before #65) | 0.9 s at narrow 13.3; two openings at gun 1 |
| Power check | Arc Gate pylon | about 3 s at typical power; long but possible at gun 1 | 40 | 3 s at narrow 13.3; 6 s at gun 1 (a pylon is on screen for about 10 s) |
| Set piece | Ferry | about 10 s at perfect power: at least two launch and ring cycles | 300 in Stage 1 (360 before #97, 400 before #65), 540 in Stage 2 (640 before #97) | Stage 1: 10 s perfect and 18 s typical at 0:56, 9 s / 10 s at 1:33. Stage 2: 11.6 s perfect, 18 s typical |

A typical player can take up to 18 s on a Ferry: it holds position for that
long before leaving (see Ferry).

### Losing a life

- The gun level drops by 1 (never below 1).
- The Ward is lost, and so is one Drone (the lower one first).
- Speed, Tail and bombs are kept (bombs are topped up, see above).
- The Stage rewinds to the latest Restart Point (DESIGN.md). **Everything
  after that Restart Point plays again,** including its Formations and the
  Power-ups they drop, so a lost G can usually be won back within about 30 s.
  Score earned from the replayed section counts. Replaying it already cost a
  life, which is the price.

A strong player only takes a dent from one mistake. A player who keeps losing
lives slides back toward level 1, which is the natural easing that a
fixed-difficulty game can offer.

### Saved state

`Session.power_ups` holds this JSON shape. The Save records it at a Stage clear,
and it is cleared at the Cabinet Transition:

```json
{ "gun": 1, "drones": 0, "tail": false, "speed": 0, "ward": false, "bombs": 2 }
```

Practice starts from this default.

## Enemies

All are original machines of the Static. Enemies face left. "Aimed" means aimed
at the Hero's position at the moment of firing, with no leading. The
Barnacle is the exception: it fires along its barrel (see below).

- Enemy bullets are 5×5 Signal dots with a Foam core
  (`side_shooter.enemy.bullet_size: (5.0, 5.0)`), with a 2×2 hitbox
  (`side_shooter.enemy.bullet_hitbox: (2.0, 2.0)`). A bullet still on screen
  after 12 s is removed (`side_shooter.enemy.bullet_lifetime: 12.0`).
- An enemy's hitbox is its sprite shrunk by 1 px on each side
  (`side_shooter.enemy.hitbox_inset: 1.0`).
- In Stage 2 every enemy bullet speed is multiplied by 1.15
  (`side_shooter.stage2_bullet_speed_scale: 1.15`). The fastest result is the
  Barnacle at 126.5 px/s, under the 140 px/s limit in rule 1.

General fairness rules (from #11's checklist):

- No enemy fires during its first 0.5 s on screen
  (`side_shooter.enemy.fire_grace_seconds: 0.5`).
- No enemy fires when it is within 40 px of the Hero
  (`side_shooter.enemy.min_fire_distance: 40.0`).
- No aimed shot is fired at a Hero who is to the right of the enemy (the Hero
  has passed it). Rings (Ferry) and fixed fans (Clam) don't aim, so this
  doesn't apply to them.
- No more than 40 enemy bullets exist at once
  (`side_shooter.enemy.max_bullets: 40`). Further shots are skipped.
- Enemies never spawn on screen within 48 px of the Hero
  (`side_shooter.enemy.no_spawn_radius: 48.0`).

| # | Name | Stage | Sprite | HP | Score | Default Formation |
|---|---|---|---|---|---|---|
| 1 | Skiff | 1, 2 | 10×6 | 1 | 100 | V of 5 |
| 2 | Gull | 1, 2 | 12×8 | 1 | 100 | snake of 6 |
| 3 | Bellbuoy | 1 | 12×12 | 10 | 300 | single |
| 4 | Lamplighter | 1, 2 | 20×14 | 36 | 500 | single |
| 5 | Hook | 1, 2 | 14×8 | 2 | 200 | pair |
| 6 | Ferry | 1, 2 | 48×32 | 300 / 540 | 2,000 | single; launches Skiffs |
| 7 | Barnacle | 2 | 12×10 | 10 | 400 | single |
| 8 | Clam | 2 | 16×14 | 14 | 800 | pair |
| 9 | Mote | 2 | 4×4 | 1 | 50 | cloud of 10 |
| 10 | Arc Gate | 2 | pylons 10×16 | 40 per pylon | 600 per pylon | single |
| 11 | Cask | 2 | 12×8 | 3 | 150 | single |
| 12 | Spout | 2 | 10×10 | 6 | 300 | single |

HP and score keys: `<name>.hp`, `<name>.score`. Default Formation size:
`<name>.formation_size` (1 when not listed).

### 1. Skiff: the rhythm keeper

A flat dart. It flies in a V of 5 (`skiff.formation_size: 5`), with members
12 px apart horizontally and 10 px vertically
(`skiff.v_spacing: (12.0, 10.0)`), from the right at 90 px/s
(`skiff.speed: 90.0`). It holds its line to x = +40 (`skiff.peel_x: 40.0`).
Then the members peel away one by one, 0.15 s apart
(`skiff.peel_interval: 0.15`), turning at 180°/s (`skiff.peel_turn_rate: 180.0`):
the top half curves up, the bottom half curves down, and they leave at
140 px/s (`skiff.exit_speed: 140.0`). **It doesn't fire.** The threat is the
timing: shoot the tip before the V opens, or chase the halves. A Ferry also
launches Skiffs, which fly straight left at 120 px/s
(`skiff.launched_speed: 120.0`).

### 2. Gull: the wave

A swept-wing glider. A snake of 6 (`gull.formation_size: 6`), 0.25 s apart
(`gull.spacing_seconds: 0.25`), flies left at 70 px/s (`gull.speed: 70.0`)
on a sine wave with amplitude 28 px (`gull.amplitude: 28.0`) and period
1.6 s (`gull.period: 1.6`). In Stage 1 it doesn't fire. **Stage 2 twist:** the
spawn entry can set `fires: true`, and then each Gull drops one straight-left
shot at 80 px/s (`gull.shot_speed: 80.0`) as it crosses x = 0
(`gull.fire_x: 0.0`). That turns a familiar snake into a curtain.

### 3. Bellbuoy: the sea mine

A round buoy bobbing on the wave line at y = −104 (`bellbuoy.wave_y: -104.0`),
2 px up and down (`bellbuoy.bob_amplitude: 2.0`) every 1.4 s
(`bellbuoy.bob_period: 1.4`), scrolling with the sea. When the Hero comes
within 80 px horizontally (`bellbuoy.trigger_range: 80.0`), and is still to
its left, it **rings**: it flashes for 0.4 s
(`bellbuoy.telegraph_seconds: 0.4`) and then fires a fan of 3
(`bellbuoy.fan_count: 3`) aimed at the Hero, ±15° (`bellbuoy.fan_degrees: 15.0`),
at 90 px/s (`bellbuoy.shot_speed: 90.0`). Cooldown 2.0 s
(`bellbuoy.cooldown: 2.0`; 2.5 before #65). Once the Hero has passed it, it stays silent. It
teaches the player that hugging the bottom isn't free.

### 4. Lamplighter: the gunner

An angular armoured gunship with a lamp (its Signal sensor) on its nose,
a swept fin, a chin gun and twin drives. It comes in from the right at 80 px/s
(`lamplighter.speed: 80.0`), brakes over its last 24 px
(`lamplighter.brake_distance: 24.0`), never slower than 15% of that speed
(`lamplighter.brake_floor: 0.15`) so it always arrives, to stop at x = +100
(`lamplighter.stop_x: 100.0`), and hovers for 3.0 s
(`lamplighter.hover_seconds: 3.0`), bobbing 2 px (`lamplighter.bob_amplitude: 2.0`) every 1.5 s
(`lamplighter.bob_period: 1.5`).
It lights its lamp **as soon as it stops**. After 0.4 s
(`lamplighter.telegraph_seconds: 0.4`) it fires one aimed shot at
100 px/s (`lamplighter.shot_speed: 100.0`), and it fires 3 shots in all
(`lamplighter.shots: 3`), 1.0 s apart (`lamplighter.fire_interval: 1.0`;
2 shots 1.2 s apart before #65).
It reaches its stop about 1.2 s after appearing, so its first shot comes at
about 1.6 s and its second at 2.6 s. A typical player kills it in about
2.25 s, so expect one shot, and two from a slow start. Then it leaves
upward or downward at 80 px/s (`lamplighter.exit_speed: 80.0`), away from the
Hero's half of the screen. It's the first enemy worth focusing fire on.
It shows its damage and goes out in a short chain of blasts (see
[The big ships read as killable](#the-big-ships-read-as-killable)).

### 5. Hook: the ambush from behind

A hooked blade, in pairs (`hook.formation_size: 2`). A chevron blinks on the
left edge for 0.75 s (`hook.warning_seconds: 0.75`), 4 times a second
(`hook.chevron_blink_hz: 4.0`), at the row where each Hook
will appear. It then **enters from behind** and flies right at 150 px/s
(`hook.speed: 150.0`) along a row 50 px above or below the Hero
(`hook.pass_offset: 50.0`; one of the pair above, one below; larger
Formations add pairs further out, each by half an offset more,
`hook.pair_spread: 0.5`). The row is
clamped to stay at least 12 px clear of terrain and the play-area edges
(`hook.terrain_clearance: 12.0`). It U-turns at x = +110 (`hook.turn_x: 110.0`) on a half-circle of radius 14 px
(`hook.turn_radius: 14.0`) toward the Hero's side, and then charges straight left at 170 px/s (`hook.charge_speed: 170.0`),
sliding vertically at up to 85 px/s (`hook.charge_steer_speed: 85.0`) onto
the row the Hero was on when the turn ended. The slide is what makes a Hook
dodgeable: move off that row and it can't follow. It has no bullets. It rams. Drones don't stop
it. It is what makes the Tail Power-up worth having.

Stage authoring rule: Hooks only appear where the corridor is at least 120 px
tall (`side_shooter.terrain.hook_min_gap: 120.0`), so the pass rows have room.

### 6. Ferry: the carrier

A long, hard-plated carrier: a chisel prow on a spine, hangar modules
above and below the bow that launch its Skiffs, a command bridge aft (its
viewport is the Signal core) and a tall three-nozzle drive. The whole hull takes damage, and it flashes on each hit. It
crawls in from the right at 25 px/s (`ferry.speed: 25.0`) and stops with its
centre at x = +60 (`ferry.hold_x: 60.0`), about 5 s after appearing. It holds
there for up to 18 s (`ferry.hold_seconds: 18.0`; 15 before #65) and then sinks off the
bottom at 20 px/s (`ferry.sink_speed: 20.0`), taking its Power-up with it.

- It launches 2 Skiffs from its deck (`ferry.launch_count: 2`), 12 px ahead
  of its centre and 10 px apart vertically
  (`ferry.launch_offset: (-12.0, 10.0)`), 1.0 s after
  appearing (`ferry.first_launch_delay: 1.0`), then every 3.0 s
  (`ferry.launch_interval: 3.0`).
- It fires a ring of 8 bullets (`ferry.ring_count: 8`) at 70 px/s
  (`ferry.ring_speed: 70.0`) 2.0 s after appearing
  (`ferry.first_ring_delay: 2.0`), then every 2.5 s
  (`ferry.ring_interval: 2.5`; 3.0 before #65). The ring is slow and evenly spaced, so it is a
  pattern to thread through, not a wall.
- HP 300 in Stage 1 (`ferry.hp: 300`; 360 before #97, 400 before #65) and
  540 in Stage 2 (`ferry.hp_stage2: 540`; 640 before #97). At perfect power
  it lasts about 10 s, which is three or four launches and four rings. The
  longer hold leaves a typical player (about 18 s) the time the weaker gun
  needs.
- A Ferry that holds its full time and leaves has **escaped**: it dips its
  bow and dives off the bottom with its drive smoking, RETREAT blinking over
  it and its HP bar still showing what was left. It can still be shot down on
  the way out.

A Ferry counts as a one-member Formation and **always** drops a Power-up. A
Ferry is a set piece. One appears near the end of each Stage half.

### The big ships read as killable

After the #12 playtest asked whether the big ships could be destroyed at
all, the Lamplighter and the Ferry show the damage they take (#230). The
rules are unchanged; only the feedback is new.

- **Damage steps.** Their art has three damage steps on top of the whole
  ship, by HP left: cracked below 3/4 (jagged Night cracks with Rust edges,
  dead ports), battered below 1/2 (breaches torn open; the Ferry's mast
  bends and a nozzle dies, the Lamplighter's fin bends), and wrecked below
  1/4 (panels blown off, so the silhouette itself changes: the Ferry loses
  its mast, a hangar corner, its prow tip, lower hangar plating and its top
  nozzle). Battered, they smoke from the hull and now and then spark;
  wrecked, they smoke and spark constantly.
- **A stronger hit flash.** As well as the white silhouette every enemy
  shows on a hit, a big ship's art is knocked back a pixel while it flashes.
- **An HP bar under the Ferry**, from the shared kit (`kit::HealthBar`):
  32 px wide, a Foam frame round a Signal fill, with a pale stretch that
  drains behind the fill to show the HP just lost. It travels with the
  Ferry, so it shows only while the Ferry is on screen. The Lamplighter has
  none: it dies in under 3 s and its damage steps say enough.
- **A big death** (`kit::Wreck`). The kill and the score land on the
  killing shot, but the husk stays, flashing and shuddering, while a chain
  of blasts runs across its hull: 7 for a Ferry
  (`ferry.wreck_blasts: 7`), 3 for a Lamplighter
  (`lamplighter.wreck_blasts: 3`), 0.1 s apart
  (`kit.wreck.blast_seconds: 0.1`). Then it goes out in one final blast. A
  Ferry, worth more than `kit.big_explosion_score`, also gets the usual short
  hit-stop and shake on the kill, and a heavier one on the final blast
  (`kit.wreck.final_shake: 0.8`, `kit.wreck.final_hit_stop: 0.1`). Its
  points rise from where it died for 1.4 s (`kit.wreck.score_seconds`).
- **Ferry HP stays at 300 / 540.** The issue asked whether to lower it
  once the feedback was in. The 18 s typical kill is what the hold time
  was tuned for (#65, #97), and the problem the playtest found was that
  the damage didn't show, not that it took too long. Lower it only if a
  playtest with this feedback still finds the Ferry a wall.

### 7. Barnacle: the turret (Stage 2)

A dome cannon fixed to the floor or ceiling terrain and scrolling with it. Its
barrel tracks the Hero at 120°/s (`barnacle.turn_rate: 120.0`). It flashes for
0.3 s (`barnacle.telegraph_seconds: 0.3`) and then fires one shot **along its
barrel**, not straight at the Hero, at 110 px/s (`barnacle.shot_speed: 110.0`) every 1.3 s
(`barnacle.fire_interval: 1.3`; 1.6 before #65). Because the barrel lags, a Hero who moves
fast across its face makes it miss. **It never fires backward:** once the Hero has
passed it, it falls silent. You can deal with a Barnacle by killing it or by
getting past it. A floor Barnacle takes one bomblet (#231); a ceiling one can
only be shot.

### 8. Clam: the timing lock (Stage 2)

A hovering shell, in pairs (`clam.formation_size: 2`), the second 48 px
below the first (`clam.pair_spacing: (0.0, -48.0)`). It drifts left with the
scroll and bobs 3 px (`clam.bob_amplitude: 3.0`) every 2.0 s
(`clam.bob_period: 2.0`). It is closed for 2.0 s (`clam.closed_seconds: 2.0`)
and immune to all damage then, the Undertow included (shots spark off it). It
then opens for 1.0 s (`clam.open_seconds: 1.0`) to show a Signal core, and
fires a fan of 5 (`clam.fan_count: 5`), 60° wide (`clam.fan_degrees: 60.0`),
at 100 px/s (`clam.shot_speed: 100.0`) straight left. **It only takes damage
while open.** Clams reward a player who waits for the opening.

### 9. Mote: the swarm (Stage 2)

A flickering speck. A cloud of 10 (`mote.formation_size: 10`) appears within a
40 px radius (`mote.cloud_radius: 40.0`) at the right edge. Each Mote homes on
the Hero at 65 px/s (`mote.speed: 65.0`) with a slow turn rate of 90°/s
(`mote.turn_rate: 90.0`), so a sharp turn shakes it off. After 8 s
(`mote.lifetime: 8.0`) a Mote dissolves for no points, and its cloud can no
longer be cleared. Killing the whole cloud is a Formation clear. Motes are the
Static itself: the swarm the Wren is chasing.

### 10. Arc Gate: the hazard (Stage 2)

Two pylons, one on the floor and one on the ceiling, with a 4 px wide electric
arc between them (`arc_gate.arc_width: 4.0`). The arc is live for 1.2 s
(`arc_gate.on_seconds: 1.2`) and off for 0.8 s (`arc_gate.off_seconds: 0.8`).
It flickers faint Foam for 0.3 s before it switches on
(`arc_gate.telegraph_seconds: 0.3`) and is solid Foam while live. Foam, not
Spark, because Spark is the Hero's colour.
A Stage file places the pylons with `floor_y` and `ceiling_y` on the spawn
entry. Both are expected; if one is missing the game logs a warning and uses
-100 / 92, just inside the play area. Touching the live arc is a hit, and the live arc stops Hero shots.
Destroying either pylon (40 HP, 600 points each) kills the arc for good.
Pylons sit against the walls, so killing one means flying close to the floor
or ceiling. That's quick at high power and a long, risky job at gun 1, where
timing the gap is the better choice. Each Arc Gate is a check on how strong
the player is.

### 11. Cask: the prize on the floor (Stage 2, #231)

A squat ore cask on the floor terrain, scrolling with it. It never fires:
it is a target, worth 150 points (`cask.score: 150`), there to make a bomb
run pay. HP 3 (`cask.hp: 3`), so one bomblet or three gun shots from a Wren
flying low. Casks come in short rows on hilltops, where they are easy to
see and a stick of bomblets clears the row. Rust hull, Foam outline, a
Signal seal on its lid.

**Ground pieces are solid.** A Cask or Spout is an enemy like a Barnacle:
touching one costs a life (or the Ward), the same as touching any enemy.
Their tops count as the floor for the corridor rule, so the 72 px minimum
(`terrain.min_gap`) is measured from the top of the tallest ground piece
in a stretch to the ceiling above it, not from the terrain line.

### 12. Spout: the upward launcher (Stage 2, #231)

A squat vent on the floor that throws slow shots straight up. When the Hero
is to its left and no more than 96 px from it along x
(`spout.trigger_range: 96.0`), it flashes for
0.4 s (`spout.telegraph_seconds: 0.4`) and fires one shot upward at 60 px/s
(`spout.shot_speed: 60.0`, 69 in Stage 2 after the 1.15 scale), then waits
1.6 s (`spout.cooldown: 1.6`). The shot drifts left with the terrain, so it
rises in a column over the Spout. That column is in the way of a Wren
flying low, and a gun aimed level passes over a Spout on the floor, so the
answer is a bomblet dropped before you get there. HP 6 (`spout.hp: 6`),
300 points (`spout.score: 300`). The shared fairness rules hold: no shot in
its first 0.5 s, none within 40 px of the Hero, none once the Hero has
passed it. Rust hull, Foam outline, Signal throat.

## Stage 1: Low Tide

- **Theme:** open sea at dusk. Far layer: a sky in dithered horizontal bands
  (Night to Slate). Mid layer: distant sea stacks and a lighthouse silhouette
  (Slate). Near layer: a wave crest strip along the bottom 16 px (Sea and
  Slate). The waves are scenery only, with no collision.
- **Scroll:** 30 px/s, rising to 36 px/s for the final 48 s (Stage file).
- **Length:** about 116 s (1:56) at normal speed; 2:26 before #134, 2:52 before #97, 3:30 before #65.
- **Restart Points:** 0:00, 0:32, 1:08.
- **New ideas:** every enemy from 1 to 6 is introduced here, one at a time.
- **Bomblets (#231)** work here too, with no ground to hit: they fall off the
  bottom of the screen. The Bellbuoys on the wave line are the one ground
  target, and one bomblet sinks a Bellbuoy, so the 0:24 Bellbuoy teach doubles
  as the bomblet teach. The Stage file is unchanged.

Pacing outline (times at normal speed; "→ X" means the Formation drops
Power-up X):

| Time | Beat | What happens |
|---|---|---|
| 0:00 | calm | Restart Point. Open water, music starts, the Wren flies in. |
| 0:03 | test | Skiff Vs high and low, then middle → **G** (gun 2). The first V is the teach. |
| 0:14 | teach | Gull snake, top to bottom. |
| 0:18 | twist | Two Gull snakes crossing in opposite phase → **D**. |
| 0:24 | teach | First Bellbuoys on the wave line, two in a row, nothing else. |
| 0:27 | test | Skiff V over a Bellbuoy → Formation bonus. |
| 0:30 | breathe | Quiet sea. The lighthouse passes. |
| 0:32 | calm | **Restart Point.** |
| 0:34 | teach | One Lamplighter alone. |
| 0:39 | test | Lamplighter pair plus a Gull snake → **S**. |
| 0:46 | test | Skiff Vs from alternating sides of centre, Bellbuoys below, a Gull snake through them → **G** (gun 3). |
| 0:56 | set piece | **Ferry** with Skiff launches → **B**. |
| 1:08 | calm | **Restart Point.** Scroll rises to 36 px/s. |
| 1:10 | teach | Hook warning chevron, then one Hook pair from behind. |
| 1:15 | twist | Hooks behind while a Lamplighter holds the front, then a Skiff V → **W**. |
| 1:24 | test | Gull snakes, Bellbuoys, a Lamplighter and a Skiff V → **D** (second drone). |
| 1:33 | set piece | **Ferry** with Hook pairs and a Gull snake. The finale → **G** (gun 4). |
| 1:56 | end | The sea stacks close in toward cliffs ahead (a hint of Stage 2). The scroll ends: Stage clear. |

The Ferry beats (0:56 and 1:33) leave 23 or 24 s for the Ferry to come in
and hold its full 18 s. Nothing else is scheduled over a Ferry except its named escorts.

A player who clears everything leaves Stage 1 with gun 4, 2 drones, Speed 1,
Ward, and 3 bombs. That is near full power, which Stage 2's new threats then
test. A typical player has missed a Formation or two and lost a life. Since
the rewind replays the lost Power-ups, they usually finish at gun 3 with one
or two drones.

## Stage 2: The Foundry

- **Theme:** the Static's foundry, cut into the sea cliffs. Far layer: Rust
  furnace glow behind Slate gantries. Mid layer: chains and pipes. Near layer:
  **solid terrain** on the floor and ceiling, built from 8×8 tiles
  (`side_shooter.terrain.tile_size: 8.0`; Slate with Rust seams).
- **What's new:**
  - **Terrain walls.** Touching terrain costs a life (or the Ward). Floor and
    ceiling heights are keys in the Stage file (`terrain: [(at, floor,
    ceiling)]`), joined by straight ramps and snapped to the 8 px tile grid
    measured from the play-area edges. The corridor is
    never less than 72 px tall (`side_shooter.terrain.min_gap: 72.0`), checked
    against the 12×6 terrain hitbox. Where Hooks appear it is at least 120 px.
  - New enemies: Barnacles on the terrain, Clams, Mote clouds, Arc Gates,
    and the ground pieces Casks and Spouts (#231).
  - **A floor all the way (#231).** From 0:02 to the run-out there is
    always a floor, and it rolls: low hills 8–24 px high on 16–32 px ramps,
    between y = −104 and −72 wherever the corridor is otherwise open. The
    open halls keep their height by lifting or removing the ceiling, not by
    dropping the floor. The floor is the bombing range: Barnacles, Casks and
    Spouts stand on it.
  - **Bomb runs (#231).** Two stretches where the ceiling comes down to
    88 px above the floor, over a field of Spouts, Casks and a Barnacle.
    That leaves 78 px over a Spout or a Barnacle (both 10 px high), above the 72 px minimum measured from the tops of the
    ground pieces (see Cask and Spout).
    The Wren has to fly low, a level gun passes over the ground pieces, and
    the Spouts' columns are in the way, so dropping bomblets ahead is the
    natural way through.
  - Gulls that fire, Hooks more often, bullets 15% faster.
  - Shorter breathers (about 4 s instead of 6 s).
- **Scroll:** 32 px/s, dropping to 26 px/s in the narrow passages so the
  terrain stays fair, and rising to 40 px/s for the run-out (Stage file).
- **Length:** about 116 s (1:56) at normal speed; 2:24 before #134, 2:58 before #97, 3:45 before #65.
- **Restart Points:** 0:00, 0:30, 1:03, 1:34. There are more than in Stage 1
  because terrain deaths come in clusters.

| Time | Beat | What happens |
|---|---|---|
| 0:00 | calm | Restart Point. Cliff mouth: terrain rises from the floor only. |
| 0:02 | teach | **Bomblets** (#231): the floor rolls in with a row of three Casks on a hilltop, nothing shooting. |
| 0:04 | teach | Floor Barnacles, one at a time (two). |
| 0:09 | teach | One Spout alone on a hill as the ceiling comes in (#231). |
| 0:11 | test | Ceiling appears. Barnacles above and below, plus a Skiff V → **T**. |
| 0:23 | twist | Firing Gulls (Stage 2 variant) in an open hall, 2.5 s apart, a pair of Casks on the floor below them. |
| 0:28 | teach | One Clam pair in open space. |
| 0:29 | breathe | Wide chamber, gantries in the background. |
| 0:30 | calm | **Restart Point.** |
| 0:30 | test | **Bomb run 1** (#231): the ceiling drops to 88 px over two Casks, a Spout, a floor Barnacle, a Spout and two more Casks, then rises into the narrow corridor. |
| 0:32 | teach | First Mote cloud → **S**. It rises out of bomb run 1's mouth (low, at y = −60) into the open hall where the Hero is. |
| 0:39 | test | The corridor narrows to 100 px (the nearest the tile grid allows to 96). Barnacles plus a Lamplighter. Scroll 26 px/s. |
| 0:48 | teach | First Arc Gate, alone, in a straight corridor. |
| 0:51 | test | Two Arc Gates 80 px apart with a Mote cloud → **G**. |
| 0:58 | test | **Bomb run 2** (#231): out of the narrow corridor the ceiling drops to 88 px over a Spout, two Casks and a Spout, then opens out. |
| 1:03 | calm | **Restart Point.** |
| 1:11 | twist | Hooks from behind in a 132 px corridor (the Tail pays off), a Skiff V ahead → **W**. |
| 1:16 | set piece | **Ferry** in the great furnace hall, with Barnacles and Casks on the floor and a firing Gull snake → **D**. |
| 1:29 | breathe | Short. Steam vents (scenery only), a low hill. |
| 1:34 | calm | **Restart Point.** |
| 1:36 | test | The gauntlet: a 76 px corridor (the narrowest in the Stage) with an Arc Gate, Barnacles, then a Mote cloud → **B**. |
| 1:50 | run-out | Scroll rises to 40 px/s. The ceiling lifts away and the terrain ramps up into a vertical shaft full of rising Motes (no collision, scenery). |
| 1:56 | end | The scroll ends at the shaft. Stage clear, then the Cabinet Transition (the Wren banks upward). |

#65 cut the second Clam beat (Clams high in an open hall) and shortened the
breathers and the run-out.

#231 adds the floor, the ground pieces and the two bomb runs without
changing the Stage's length (1:56, #139), its scroll speeds, its Restart
Points or its Power-ups. The narrow corridor (0:39), the Arc Gates and the
gauntlet keep their terrain, because their pylon heights and the 72 px
minimum are already tuned.

**Where the bomb runs went (the Stage file, #231).** The times in this table
are when a beat *enters* on the right. The Hero meets terrain about 270
scroll px (8 s) later. Measured that way, the slots first planned for the
bomb runs (1:06 and 1:28) don't work. All of 1:01–1:14 must keep a 120 px
corridor for the Hooks (`hook_min_gap`), and 1:16–1:39 is under the Ferry,
which holds at screen x 60 at y = 30, so a lowered ceiling would bury it.
So bomb run 1 takes the end of the 0:29 chamber, after the Clam and before
the narrow corridor, and is reached at about 0:39–0:44. Bomb run 2 takes the
0:57 breather between the narrow corridor and the Hooks' stretch, and is
reached at about 1:03–1:06. Bomb run 2 enters before the 1:03 Restart Point,
as the last Arc Gate already did, so after a lost life there it is replayed
empty. Its low ceiling starts more than 100 px (3 s) ahead of the Wren's
respawn, which the Restart Point check holds. The Spout teach moved to 0:09
(reached at about 0:18), so the Spout is taught before either run.

The Stage tests hold the layout to this section:
- Casks, Spouts and floor Barnacles stand on flat floor.
- The ceiling is at least 72 px above every Cask and Spout.
- There is a floor from the cliff mouth to the run-out.
- There are exactly two bomb runs, each with at least two Spouts and two Casks.

For a perfect player, the T, the second S and the fourth bomb are new in
Stage 2. G and D are already at their maximum and become medals, and the W is
new only if the Ward was used up. A player who lost lives gets those same
drops as a way back to full power before the Transition.

## Scoring

| Event | Points | Key |
|---|---|---|
| Each enemy | its score (see the enemy table) | `side_shooter.enemies.<name>.score` |
| Formation cleared with no Power-up | 100 × members | `side_shooter.score.formation_bonus_per_enemy: 100` |
| Power-up picked up when already maxed | 1,000 | `side_shooter.score.maxed_power_up: 1000` |
| Bullet cancelled by the Undertow | 10 each | `side_shooter.score.bomb_cancel: 10` |
| Stage clear | 3,000 | `side_shooter.score.stage_clear: 3000` |
| No-miss bonus (Stage cleared without losing a life) | 5,000 | `side_shooter.score.no_miss: 5000` |

The Stage clear and no-miss bonuses are awarded at the end of the scroll,
before the Stage Card, through `ScoreGained`. Score from a section replayed
after a Restart Point counts normally.

**Measured totals** (#11, remeasured for #65; the test
`extra_lives_land_where_the_design_doc_says` recomputes them from the Stage
files and tuning). A perfect Stage, bombed bullets left out (Stage 2 remeasured for #231's
13 Casks, 5 Spouts and extra Barnacle, which add 3,850):

| | Enemies | Formation bonus | Clear + no miss | Core total | Every Power-up already maxed | Ferries left to launch every Skiff | Most |
|---|---|---|---|---|---|---|---|
| Stage 1 | 18,900 | 6,600 | 8,000 | 33,500 | +8,000 | +3,200 | 44,700 |
| Stage 2 | 22,250 | 2,500 | 8,000 | 32,750 | +6,000 | +1,600 | 40,350 |

The shorter Stages lost some enemies, but the denser second halves added
others, so the totals barely moved. The extra lives still land where they
should. A flawless Stage 1 earns 25,500 before its clear bonus, so it passes
the first extra life (20,000) in the second half. The second (70,000) needs
more than both core totals (66,250 since #231; 62,400 before), so only a player squeezing out the
extras gets it before Cabinet 2.

## Playtest changes (#65)

The user's Cabinet 1 playtest (#12) found the Stages "a little long" and "a
little easy", the firing "a little much (made it too easy)", and the
scrolling "great". So the scroll speeds are unchanged, and:

| Change | Before | After | Key |
|---|---|---|---|
| Stage 1 length | 3:30 | 2:52 (2:26 after #97, 1:56 after #134) | Stage file |
| Stage 2 length | 3:45 | 2:58 (2:24 after #97, 1:56 after #134) | Stage file |
| Fire rate | 10 volleys/s | 8 volleys/s (6.7 after #97) | `shot.fire_interval` |
| Drone shots | every volley | every second volley | `shot.drone_every` |
| Full power DPS (narrow / large) | 40 / 80 | 32 / 56 (26.7 / 46.7 after #97) | (follows) |
| Lamplighter shots | 2, 1.2 s apart | 3, 1.0 s apart | `lamplighter.shots`, `fire_interval` |
| Bellbuoy cooldown | 2.5 s | 2.0 s | `bellbuoy.cooldown` |
| Barnacle fire interval | 1.6 s | 1.3 s | `barnacle.fire_interval` |
| Ferry ring interval | 3.0 s | 2.5 s | `ferry.ring_interval` |
| Ferry hold | 15 s | 18 s | `ferry.hold_seconds` |
| Ferry HP, Stage 1 | 400 | 360 (300 after #97) | `ferry.hp` |
| Clam HP | 16 | 14 (12 after #97) | `clam.hp` |

- **Cut, not compressed.** Stage 1 lost its lone first Skiff V (the first V
  of the next beat teaches it now) and about a third of each breather.
  Stage 2 lost its second Clam beat, part of the first and third breathers,
  and most of the run-out. The scroll speeds are as they were.
- **Denser second halves.** Stage 1 adds a Gull snake to the 1:16 beat, a
  Skiff V after the 2:01 Hooks, a Lamplighter at 2:16 and a Gull snake in
  the finale. Stage 2 adds a Skiff V ahead of the Hooks and a firing Gull
  snake over the Ferry.
- **Kept fair.** No new bullet is faster than before (rule 1's caps still
  hold). The Ferry and Clam changes keep each role's time-to-kill target
  reachable with the weaker gun. Restart Points still sit in quiet moments
  and pass the terrain checks.
- **Stage length moved to 2.5–3 minutes.** #67 then settled that every
  Cabinet follows, and DESIGN.md says so (#88 trimmed Cabinets 2 and 3).
- **Then to 2:00–2:30 (#97).** A third playtest said the Cabinets were
  still a little long. Each Stage lost the quiet scroll between beats (the
  teach and test beats and the set pieces are all still there; the scroll
  speeds are as they were). The Stages now last 2:26 and 2:24.
- **Then to about 1:56 (#134).** The fourth playtest still found them "a
  little long", so each Stage lost about 20% (Stage 1 146 → 116 s, Stage 2
  144 → 116 s), again by cutting and tightening beats with the scroll
  speeds untouched. Every teach, test and set piece is still there, and so
  is every Power-up in the same order. Stage 1 lost one of its three teach
  Bellbuoys and the dead air between beats. Stage 2 lost its third lone
  floor Barnacle, the empty halls around the firing Gulls and the Clam,
  slack inside the narrow corridor and the gauntlet, and part of the
  run-out. What was kept on purpose: each Ferry still gets 23 s or more to
  come in and hold its full 18 s, the Hooks still enter at least a screen
  after the narrow corridor ends (the `hook_min_gap` rule), the first Arc
  Gate is still alone (100 px ahead of the pair), and the Ferry still
  meets the gauntlet no sooner than before. This is under DESIGN.md's
  2–2.5 minutes of scroll. Each lost life replays from the last Restart
  Point: on average half a section, about 6–9 s in Stage 1 (sections of
  32, 36 and 48 s) and 7–8 s in Stage 2 (30, 34, 30 and 22 s), plus about
  3 s for the fly-in. So a decent player who loses one or two lives plays
  about 2:05 to 2:20. #139 asks the user
  whether DESIGN.md should say so.

## Sound and music (for #10)

- Stage 1 track: driving, about 150 BPM, minor key, an arpeggiated bass under
  a bright square lead. Hopeful, heading out.
- Stage 2 track: about 160 BPM, darker, heavier noise-channel percussion,
  with the lead an octave lower. In the last 20 s it should sound like
  climbing (rising sequences).
- Effects to cover: Hero shot (a short, quiet tick, since it plays 10×/s),
  lance shot, bomblet drop (a soft falling blip) and bomblet burst (a short
  low thud, quieter than an enemy explosion), Undertow, each Power-up letter (a rising chirp, with a different
  top note per type), maxed medal, enemy hit (spark), small and large
  explosions, Clam shell ping (shots bouncing off), Arc Gate hum, Hook warning,
  Ward break, lost life, and a "STAGE CLEAR" sting.

## Proposed `tuning.ron` section

For #7 and #8 to copy. The values are the ones above.

```ron
side_shooter: (
    stage2_bullet_speed_scale: 1.15,
    hero: (
        hitbox: (4.0, 4.0), terrain_hitbox: (12.0, 6.0),
        speed: 100.0, speed_step: 20.0, edge_margin: 4.0,
        start: (-110.0, 0.0), entry_from_x: -176.0, entry_seconds: 1.0,
        respawn_invulnerable_seconds: 2.0, hit_stop_seconds: 0.15,
    ),
    shot: (
        fire_interval: 0.15, speed: 360.0, damage: 1, size: (8.0, 2.0),
        twin_spacing: 6.0, spread_degrees: 10.0,
        lance_size: (12.0, 3.0), lance_damage: 2,
        tail_every: 2, drone_every: 2, max_on_screen: 96,
    ),
    bomb: (starting: 2, max: 4, ring_speed: 420.0, damage: 12, invulnerable_seconds: 1.0,
           chord_window: 0.1),
    bomblet: (drop_interval: 0.5, size: (4.0, 4.0), drop_offset: (0.0, -8.0),
              launch: (50.0, 0.0), gravity: 320.0, damage: 10, blast_radius: 10.0),
    hint_seconds: 4.0,
    power_up: (
        size: (10.0, 10.0), pickup_box: (14.0, 14.0), edge_inset: 16.0,
        drift_speed: 30.0, bob_amplitude: 3.0, bob_period: 1.2,
        gun_max: 4, drone_max: 2, drone_offset: 14.0, speed_max: 2,
        ward_invulnerable_seconds: 1.0, ward_push: 8.0,
    ),
    terrain: (tile_size: 8.0, min_gap: 72.0, hook_min_gap: 120.0),
    enemy: (
        bullet_size: (5.0, 5.0), bullet_hitbox: (2.0, 2.0), hitbox_inset: 1.0,
        fire_grace_seconds: 0.5, min_fire_distance: 40.0, max_bullets: 40,
        no_spawn_radius: 48.0,
    ),
    enemies: (
        skiff: (hp: 1, score: 100, formation_size: 5, v_spacing: (12.0, 10.0),
                speed: 90.0, peel_x: 40.0, peel_interval: 0.15, peel_turn_rate: 180.0,
                exit_speed: 140.0, launched_speed: 120.0),
        gull: (hp: 1, score: 100, formation_size: 6, spacing_seconds: 0.25,
               speed: 70.0, amplitude: 28.0, period: 1.6, shot_speed: 80.0, fire_x: 0.0),
        bellbuoy: (hp: 10, score: 300, wave_y: -104.0, bob_amplitude: 2.0, bob_period: 1.4,
                   trigger_range: 80.0, telegraph_seconds: 0.4, fan_count: 3,
                   fan_degrees: 15.0, shot_speed: 90.0, cooldown: 2.0),
        lamplighter: (hp: 36, score: 500, speed: 80.0, brake_distance: 24.0, stop_x: 100.0,
                      hover_seconds: 3.0, bob_amplitude: 2.0, bob_period: 1.5, telegraph_seconds: 0.4,
                      shots: 3, shot_speed: 100.0, fire_interval: 1.0, exit_speed: 80.0),
        hook: (hp: 2, score: 200, formation_size: 2, warning_seconds: 0.75, speed: 150.0,
               pass_offset: 50.0, terrain_clearance: 12.0, turn_x: 110.0, turn_radius: 14.0,
               charge_speed: 170.0, charge_steer_speed: 85.0, pair_spread: 0.5),
        ferry: (hp: 300, hp_stage2: 540, score: 2000, speed: 25.0, hold_x: 60.0,
                hold_seconds: 18.0, sink_speed: 20.0,
                launch_count: 2, first_launch_delay: 1.0, launch_interval: 3.0,
                ring_count: 8, ring_speed: 70.0, first_ring_delay: 2.0, ring_interval: 2.5),
        barnacle: (hp: 10, score: 400, turn_rate: 120.0, telegraph_seconds: 0.3,
                   shot_speed: 110.0, fire_interval: 1.3),
        clam: (hp: 12, score: 800, formation_size: 2, pair_spacing: (0.0, -48.0),
               bob_amplitude: 3.0, bob_period: 2.0,
               closed_seconds: 2.0, open_seconds: 1.0, fan_count: 5, fan_degrees: 60.0,
               shot_speed: 100.0),
        mote: (hp: 1, score: 50, formation_size: 10, cloud_radius: 40.0, speed: 65.0,
               turn_rate: 90.0, lifetime: 8.0),
        arc_gate: (hp: 40, score: 600, arc_width: 4.0, on_seconds: 1.2, off_seconds: 0.8,
                   telegraph_seconds: 0.3),
        cask: (hp: 3, score: 150),
        spout: (hp: 6, score: 300, trigger_range: 96.0, telegraph_seconds: 0.4,
                shot_speed: 60.0, cooldown: 1.6),
    ),
    score: (formation_bonus_per_enemy: 100, maxed_power_up: 1000, bomb_cancel: 10,
            stage_clear: 3000, no_miss: 5000),
)
```

## Decisions and reasons

- **Power-ups are placed by hand, not random.** A designed curve guarantees the
  steady growth that makes a shooter satisfying, and keeps a fixed-difficulty
  game predictable.
- **HP comes from time-to-kill targets, not guesswork.** Each role has a target
  at the power a player is expected to have, so growing stronger is
  noticeable, and the set pieces still get to play out.
- **Lose one step, not everything.** Losing all power after one mistake is the
  genre's harshest convention, and it makes recovery from a Restart Point
  frustrating in a one-Run, no-continue design. The rewind replays the lost
  Power-ups, so the way back is short.
- **Two hitboxes.** A small one for bullets (fair dodging) and a larger one for
  terrain (the visuals match), because terrain is new in Stage 2.
- **Enemies have Foam outlines that backgrounds never use.** Same reasoning as
  the bullet colour: you can always see what can hurt you.
- **The bomb cancels bullets into points.** It rewards using the bomb rather
  than hoarding it, and it reads clearly on screen.
- **No enemy fires backward, and every aimed shot is announced.** This keeps
  the pace fast but readable, and #11 can check it.
- **The Stage 2 ending is a shaft.** It sets up the 1 → 2 Cabinet Transition
  without needing a boss (DESIGN: no bosses).

## Decisions made while building the Wren (#7)

- **The Wren's start and respawn spot is `side_shooter.hero.start`.** The kit
  moves the Hero to the Restart Point's `hero` position, then the Cabinet
  replaces that with the fly-in to `hero.start`. Stage files can leave
  `hero` out.
- **The 14×14 pickup box** is done by giving each capsule a hitbox of
  `size + pickup_box − hero.hitbox` (20×20). Against the Wren's 4×4 hitbox it
  overlaps in exactly the cases where the capsule touches the 14×14 box.
- **The Wren blinks while invulnerable**, whether from the respawn, the
  Undertow or the Ward. The blink is the kit's single "can't be hit" signal.
- **Bomb and fire are locked during the fly-in.** The Wren can't be steered
  then, so it can't bomb either.
- **Drones are numbered:** the first flies above the Wren and the second
  below, so losing "the lower one first" removes the second.
- **The gun keeps its leftover time** between volleys, so it fires a
  steady number of volleys a second at any frame rate (30 to 144 fps are tested). A frame long
  enough to owe two volleys still fires only one. (10 volleys a second
  then; 8 since #65.)
- **The Undertow is a ring, not a disc.** Each frame it touches only what its
  edge sweeps over (a band two frames wide, so slower enemy bullets flying
  inward can't slip through). Bullets fired into the area it has already
  passed are not cancelled. Enemies it kills go through the kit's `Hurt`
  path, so they count as destroyed and bombed Formations still drop their
  Power-up.
- **The Wren's position is not rounded to whole pixels** while steering. At
  100 px/s a frame is about 1.7 px, and rounding each frame would change the
  speed. Snapping what is drawn to the pixel grid is the camera's job.
- **Angled shots are drawn along their path,** but their hitbox stays
  axis-aligned (8×2). At 10° the difference is under a pixel.
- **The Stage-clear and no-miss bonuses are paid by the Stages module (#9),**
  which owns the end of the Stage.

## Graphics pass (#101)

Decisions from the graphics pass. Gameplay, sizes and hitboxes are unchanged.

- **Enemy sprites.** Each enemy has its own sprite file, `assets/sprites/c1_*.txt`,
  at the size in the enemy table: a 1 px Foam outline, a hull lit from the top
  (Sea or Rust above, Slate below), Night detail lines, and Signal only on the
  eye or core. No Spark or Ember on an enemy. Idle loops: Skiff fins, Gull
  wingbeat, Bellbuoy rocking, Lamplighter and Hook exhaust, blinking Ferry
  hull lights, Mote flicker, Arc Gate coils. The Hook is mirrored while it
  flies right, so it faces the way it flies.
- **State frames.** A Ferry below half HP shows battered frames (holes,
  scorch marks, a bent mast). A Clam shows a cracking frame 0.25 s before it
  opens (a look constant in `enemies/look.rs`: the shell is shut and immune
  either way), then the open frame with its core in the gap.
- **Hit flash.** The enemy entity keeps an invisible hull-coloured sprite, so
  the kit's explosion takes the hull colour and its white hit flash is shown
  as a white silhouette over the art.
- **Low Tide backdrop.** Dusk clouds and a far coast in *dithered* Slate (the
  dither reads as a darker in-between tone, so they sit behind the solid sea
  stacks). Sea stacks, reefs, a wreck and the lighthouse are spread along the
  whole Stage at uneven gaps, so nothing on the horizon repeats. The headland
  the Foundry is carved into rises in over the last stretch, so Stage 1 leads
  into Stage 2's cliff mouth. Placement numbers are looks, kept as constants in
  `stages/scenery.rs`.
- **Foundry terrain and backdrop.** Each terrain column shows three detail
  tiles from its surface inward, each a variant fixed per column: the lip,
  riveted plate whose seams join into one line, then rock. Below them the
  terrain stays solid Slate, so it still reads as one wall. Five furnace
  silhouettes in dithered Slate, with Rust glow in their windows, stand on
  the bottom edge far behind the gantries. Terrain hitboxes are unchanged.
- **The Wren banks.** `hero.txt` gains bank-up (frames 2-3) and bank-down
  (frames 4-5) pairs, chosen from the vertical steer. The Wren is level while
  it flies in. Other Cabinets keep using frames 0-1, so the shared sprite is
  unchanged for them.
- **Terrain steps.** Where a terrain column stands taller than its neighbour,
  its exposed side gets a 1 px Rust edge to match the Rust lip on top, so
  steps read as edges rather than one flat Slate mass. It's drawn only, with
  no collision.
- **The Ferry's moment.** On station the Ferry rocks gently (±0.025 rad over
  3 s). Once it starts to sink it tips bow-up, up to 0.2 rad, so a Ferry that
  escapes visibly goes down. Below half HP it already shows its battered
  frames. Rotation is a look only: collision ignores it.

## Ground bombs (#231)

The user's playtest on #12 asked for Stage 2 to have bombs dropping onto the
turrets below, in the manner of the old terrain-hugging shooters. The user
then decided the buttons on #231: **A fires, B drops ground bombs (in both
Stages), A+B together sets off the Undertow.** Decisions made from there:

- **Bomblets are the name** (code and docs) for the ground bombs, so "bomb"
  and the `side_shooter.bomb` keys keep meaning the Undertow, its count,
  its icons and the **B** Power-up (+1 Undertow). That avoids renaming
  saved state (`bombs` in the Save) for a button change.
- **A chord window, not "B while A is held".** Holding A to fire is the
  normal state, so treating any B press while A is down as the Undertow
  would make bombing and firing at once impossible. Instead the two presses
  must land within 0.1 s of each other, the usual meaning of "press both
  buttons" in arcade games. The press is never delayed: whatever the first
  button did in that 0.1 s stands.
- **A fixed arc.** A bomblet doesn't inherit the Wren's movement, so where
  it lands depends only on where it was dropped. A player can learn the
  lead (about 40 px from the middle of the screen) and the autopilot can
  compute it.
- **Small, unlimited, rate-limited.** One every 0.5 s with 10 damage gives
  20 damage a second against the ground, a little more than a gun-2
  stream (13.3), but only downward. That's strong enough that bombing is the way to clear the floor
  and weak enough that it never replaces the gun.
- **Ground pieces keep their Stage-file height.** Like Barnacles today, a
  Cask or Spout's `pos.y` is written in the Stage file at floor + half its
  height, and the Stage tests check that it sits on the floor and that the
  floor under it is flat while it is on screen. Nothing is snapped at run
  time, so the Stage file stays the one place to read the layout.
- **The floor rises, the halls stay.** The open halls (Gulls, the Clam, the
  Motes, the Ferry) were open so those enemies had room. They keep that
  room: the floor there is low (−104 to −96) and the ceiling stays away.
- **Checks.** The Stage tests gain: every Cask and Spout sits on the floor,
  the bomb runs keep the 72 px minimum, and a play-through by an autopilot
  that holds A, flies the middle of the corridor and drops bomblets
  wherever a ground piece is in its landing zone. It must clear both Stages,
  never touch terrain, and destroy every Spout and Cask in the two bomb runs
  with bomblets. The Attract demo's STATIC TIDE script drops bomblets and
  sets off one Undertow, so the demo shows all three controls.
- **As built (#231).** The autopilot is `side_shooter/autopilot.rs`, and
  `?autopilot` turns it on in the browser too. That is how
  `tests/web/stages.mjs` now flies Cabinet 1. It steers for the middle of
  the tightest corridor over the next 120 px, so it is already low when a
  bomb run's ceiling comes down. It holds B only when a bomblet dropped now
  would land on a ground piece. The play-through is
  `side_shooter/stage_checks.rs`. The gun can't reach a piece on the floor
  from the corridor's middle: with B switched off, every Cask and Spout
  survives the run.
