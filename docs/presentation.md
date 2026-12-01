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

- **Cabinet Transitions:** the incoming Cabinet's marquee replaces the old
  plain caption. The "CABINET N  GENRE" line sits under it. The outgoing
  "<MARQUEE> CLEAR!" line stays as text.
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
a 1-pixel line in the Cabinet's accent colour; grey `SCORE` and `LIVES`
labels with white numbers; the Stage (`1-2`, `PRACTICE 3-1`, `DEMO`) in the
accent colour in the middle. The strip is slightly see-through, so a
bullet passing behind it is still visible. Each Cabinet's own indicators
(bomb stock) stay where the Cabinet puts them.
