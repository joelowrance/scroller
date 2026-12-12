# Presentation

How the game looks and feels around the play itself, from the presentation
pass (#30). It sits inside the settled "Look and sound" design in
[DESIGN.md](DESIGN.md); the numbers are in the `presentation` and `kit`
sections of `assets/tuning.ron`.

## Title logo

"ONE MORE CREDIT" is pixel art generated in code (`src/presentation/logo.rs`)
at the canvas's own resolution, not the 5×7 font scaled up: chunky letters
drawn on a 9-row grid, slanted forward one pixel every four rows, in two
centred lines: "ONE MORE" at 2 pixels a cell over a bigger "CREDIT" at 3, filled with a sunset-chrome gradient (pale gold to orange, a dark
seam, then hot pink to violet), outlined and drop-shadowed. A white glint
sweeps across it every few seconds. The lines and letters are small tables
in that file.

## Cabinet marquees

Each Cabinet presents as its own arcade machine, so where the game shows a
marquee name big, it draws a lit marquee instead of plain text
(`src/presentation/marquee.rs`, #105). It's pixel art generated in code at the canvas's resolution:

- A dark outline, then a bevelled rail in the Cabinet's accent colour with
  a row of bulbs all the way round, then a dark line.
- A backlit panel in the accent, brightest along the middle.
- The name in the 5×7 font, filled from warm white at the top to the
  accent at the bottom, outlined and drop-shadowed.
- The bulbs chase clockwise, one in three lit, every 0.12 s.
- Each time a marquee comes into view it flickers on over half a second,
  like a cabinet being switched on. It is fully opaque, so nothing behind
  it cuts into the letters.

Where they show:

- **Cabinet Transitions:** each one opens with the cleared Cabinet's
  marquee signing off over "CLEAR!". It is already lit and chasing, with no
  power-on flicker, because that machine has been running all along. Then
  the incoming Cabinet's marquee flickers on over the "CABINET N  GENRE"
  line. Every Transition reads as one machine finishing and the next one
  switching on.
- **Title:** a lit marquee in the logo's hot pink frames "ONE MORE CREDIT"
  and its tagline. Between the menu and "PRESS A" sits a row of the four
  Cabinets' marquees, small, as if the arcade's machines stood in a line.
- **Attract Mode demo:** the demoed Cabinet's marquee lights up over the
  play for its first 2.5 s.

The Stage Cards keep their text heading; they belong to the Stage Card
pass.

## Screen shake and hit-stop

Two moments get both:

- **The Hero going down:** each Cabinet's `hit_stop_seconds` freeze, then
  the explosion and `kit.shake_on_hero_down` (unchanged).
- **A big enemy destroyed** (worth `kit.big_explosion_score` or more): a
  shake of `kit.shake_on_big_explosion` and a `kit.big_explosion_hit_stop`
  freeze. Small enemies get neither, so the effect stays special. See
  [kit.md](kit.md).

## CRT effect

Scanlines plus a slight vignette, drawn at window resolution over the
scaled-up canvas, so the art underneath is untouched. Off by default.
**V** toggles it anywhere (it is not one of the game's buttons, so the
two-button-plus-Start controls are unchanged); "CRT ON"/"CRT OFF" shows
briefly and the choice is stored as the `display` setting. The title shows
`V: CRT` small in the corner.

- The dark third of every canvas pixel row is a scanline (at least one
  window row). Below 2× there's no room for a scanline, so only the
  vignette shows.
- Scanlines and vignette are one texture, one texel per window pixel of the
  canvas, so the effect costs a single full-screen blend. It is rebuilt
  only when the integer scale changes (capped at 8×, about 20 MB).
- Cost: nothing while off. On, in the headless software renderer, it took
  frame rate from about 40 to 28 fps at 960×720 (a real GPU won't notice one
  textured quad). That's why it is opt-in.
- `crt_scanline_alpha` and `crt_vignette_alpha` set the strength.

## Fades between screens

Every screen change fades the new screen in from black over `fade_seconds`
(eased). It fades in only. A fade out would have to keep the old screen
running after it has decided to leave, and every screen (and the Stage
flow's Save rules) would have to wait for it. At 0.35 s the fade-in reads
as a smooth change and every screen switch stays instant underneath.

## HUD

One HUD for every Cabinet (`src/screens/hud.rs`): a dark strip across the
12 pixels above each Cabinet's play area (`PLAY_TOP`), edged underneath with
a 1-pixel line in the Cabinet's accent colour and a soft shadow line below
that. The strip is slightly see-through, so a bullet passing behind it is
still visible. Left to right:

- `SCORE` in grey, then six digits: leading zeros dimmed, the rest white.
  The shown score rolls up to the real one in about a quarter second.
- The Stage (`STATIC TIDE 1-2`, `PRACTICE 3-1`, `DEMO GROUND FAULT`) in the
  accent colour, centred.
- The Power-up readout: one capsule letter per Power-up the Cabinet offers,
  white once owned and dim until then, with a 2-pixel pip gauge beside the
  ones that level up (Gun, Drones, Pods, Speed). A slot flashes when it goes
  up. Each Cabinet fills `PowerUpReadout` from its Power-up state; the HUD
  only draws it. Bomb stock is not in it: the Cabinets keep their own bomb
  icons where they put them.
- One diamond per life, up to `max_lives` (5), lit in the accent colour for
  each life left.

## Stage Card

The Stage Card (`src/screens/stage_card.rs`) is framed like a marquee: dark
bands top and bottom edged in the Cabinet's accent, the Cabinet's name and
genre in an outlined panel, the Stage number large, and a Run map of all
eight Stages, each Cabinet's two in its own accent colour: the next one
blinking white under a pointer, the cleared ones lit (only in a Run;
Practice has cleared nothing), the rest dark. The headline,
the panel and the Stage number slide in over about half a second (real
time) and settle on whole pixels. All its text has a 1-pixel drop shadow
(`PixelText::shadowed`).

## The frame screens (#201)

The screens around the play share one **arcade backdrop**
(`src/presentation/arcade.rs`): a dithered night sky with twinkling stars
over a neon grid floor that runs toward the player, edged along the bottom
by a 12-pixel plain strip, like a cabinet's control panel, where the small
print sits. It's a single opaque full-canvas sprite, generated at the
canvas's resolution; a moving floor is 8 frames looped by a
`SpriteAnimation`, so it costs one draw. It's not used during play, so
the Stages' frame times are untouched.

- **Title:** the cyan floor under a violet sky. The four Cabinet marquees
  stand on the horizon. A `HI-SCORE` line across the top shows the best
  entry, and the footer holds the version, `FREE PLAY` and `V: CRT`. The
  marquee and logo moved down a few pixels to make room.
- **High Score Table:** a lit marquee sign in the logo's hot pink with
  `RANK / NAME / SCORE` columns, ordinals (`1ST`...`10TH`), dotted leaders
  and gold, silver and bronze for the top three. The rows slide in from
  the right one after another each time the table shows. The score just
  entered cycles through the Cabinets' accents the first time the table
  shows after name entry (`NewEntry`).
- **Name entry:** the title's floor. `NEW HIGH SCORE!` cycles colours, and
  the rank the score takes is shown (`9TH PLACE`). Each initial has its own
  box, and the one being set is boxed in gold with bobbing arrows above and
  below. The controls are unchanged.
- **Game Over:** the floor stops and turns red: the machine has been
  switched off. `GAME OVER` drops in letter by letter with a small bounce,
  landing before input is taken. Under `FINAL SCORE` stand the four Cabinet
  marquees: lit with their points if the Run reached them, dark
  (`MarqueeLights::dark`) with `---` if not. Practice shows only its own
  Cabinet. `PRESS A` appears once the screen takes input.
- **Pause overlay:** the Stage dims, and a lit marquee panel in the
  Cabinet's accent holds `PAUSED`, the Cabinet and Stage
  (`STATIC TIDE  STAGE 1-2`, or `PRACTICE`), the menu and, in a Run, the
  warning in red. The marquee flickers on when the panel opens.
