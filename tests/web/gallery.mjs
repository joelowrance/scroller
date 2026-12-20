// Plays a Cabinet's debug enemy gallery in headless Chromium and screenshots
// each enemy type, for review. Not part of the smoke test. Cabinet 1 is the
// default; Cabinets 2 (GROUND FAULT) and 3 (UNDERFIELD) are reached by
// clearing the Stages before them with the developer key C, as
// tests/web/stages.mjs does. GALLERY_QUERY=autopilot runs Cabinet 2's Hero
// round its maze.
// Usage: node gallery.mjs <base-url> <screenshot-dir> [cabinet 1|2|3]
// Normally run through scripts/gallery-web.sh.
import { mkdir } from "node:fs/promises";
import { chromium } from "playwright";

const [base, out, cabinetArg = "1"] = process.argv.slice(2);
const cabinet = Number(cabinetArg);
const extra = process.env.GALLERY_QUERY ? `&${process.env.GALLERY_QUERY}` : "";
if (!base || !out || ![1, 2, 3].includes(cabinet)) {
  console.error("usage: node gallery.mjs <base-url> <screenshot-dir> [cabinet 1|2|3]");
  process.exit(2);
}
await mkdir(out, { recursive: true });

// Cabinet 1: game seconds run twice as fast as real ones, timed by the wall
// clock. Cabinet 3 runs at normal speed and is timed by the game's own Stage
// clock (`scroller.debug.stage`), since its moments are close together.
const SCALE = cabinet === 1 ? 2 : 1;
const url = `${base}?debug&gallery&invincible&time_scale=${SCALE}${extra}`;

// When to look, in game seconds after the Stage starts (see
// assets/stages/1-gallery.ron, which scrolls 30 px per second).
const moments1 = [
  [3.0, "skiff-v-peeling"],
  [13.5, "gull-snake"],
  [27.5, "bellbuoys-ringing"],
  [32.5, "lamplighter-hover"],
  [40.4, "hook-warning"],
  [42.0, "hooks-passing"],
  [51.0, "ferry-launching"],
  [54.5, "ferry-ring"],
  [68.0, "barnacles"],
  [75.8, "clams-open"],
  [86.0, "mote-cloud"],
  [96.0, "arc-gate"],
  [102.8, "gulls-firing"],
];

// Cabinet 3 (see assets/stages/3-gallery.ron; the times are what
// `the_gallery_shows_each_enemy_at_work` measures on the model, less about
// 0.6 s for the Auger, which in play reaches its strut sooner).
const moments3 = [
  [0.5, "dens"],
  [1.0, "auger-boring"],
  [2.0, "strut-rumble"],
  [3.2, "auger-buried"],
  [6.0, "creep-in-seam-seeper-puddles"],
  [10.4, "creep-bulge"],
  [12.0, "creep-surfaced"],
  [39.0, "before-the-stir"],
  [40.4, "stir-sleeper-waking"],
  [43.0, "sleeper-out"],
];
// Cabinet 2's maze (see assets/stages/maze-gallery.ron): every hunter is
// released at the Hero's first move, made just after the first shot.
const moments2 = [
  [0.5, "waiting-for-the-first-move"],
  [1.0, "in-the-doorway"],
  [2.0, "out"],
  [3.5, "skulk-rattle-or-out"],
  [5.0, "warden-after-its-grace"],
  [7.0, "latch-doors"],
  [10.0, "chase"],
  [14.0, "chase-later"],
];
// BREACH LINE, Cabinet 3 behind `GALLERY_QUERY=arena` until #272's step 4
// (see assets/stages/arena-gallery.ron): the Hero presses after the first
// shot, the Breaches glow for a second, then every kind comes out while the
// Tether pair's wire cycles (3 s from that press: off, flickering, live), so
// three shots a second apart catch it in its states.
const momentsArena = [
  [0.5, "waiting-on-the-pad"],
  [1.2, "breaches-glowing"],
  [2.6, "climbing-out"],
  [4.0, "every-kind-out"],
  [5.0, "wire-cycle-a"],
  [6.0, "wire-cycle-b"],
  [7.0, "wire-cycle-c"],
  [9.0, "reeler-and-spitter-at-work"],
];

const arena = cabinet === 3 && extra.includes("arena");
const moments = arena ? momentsArena : { 1: moments1, 2: moments2, 3: moments3 }[cabinet];

const errors = [];
const browser = await chromium.launch({
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
});
const page = await (await browser.newContext({ viewport: { width: 960, height: 720 } })).newPage();
page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
page.on("pageerror", (e) => errors.push(e.message));

const wait = (ms) => page.waitForTimeout(ms);
const tap = async (key) => {
  await page.keyboard.down(key);
  await wait(150);
  await page.keyboard.up(key);
  await wait(250);
};

const read = (key) =>
  page.evaluate((k) => JSON.parse(localStorage.getItem(`scroller.${k}`) ?? "null"), key);
const clock = () => read("debug.stage");
const save = () => read("save");
const shot = (at, name) =>
  page.screenshot({ path: `${out}/${at.toFixed(1).padStart(5, "0")}-${name}.png` });
// Presses A until Cabinet `c`'s Stage `s` (0-based) is playing.
const startStage = async (c, s) => {
  for (let tries = 0; tries < 60; tries++) {
    const k = await clock();
    if (k && k.cabinet === c - 1 && k.stage === s) return true;
    await tap("Space");
    await wait(350);
  }
  return false;
};

await page.goto(url);
await page.waitForSelector("#loading", { state: "detached", timeout: 60_000 });
await page.click("#game");
await wait(500);
await tap("Space"); // NEW RUN
await wait(500);
if (cabinet === 1) {
  await tap("Space"); // play 1-1: the gallery
  const start = Date.now();
  for (const [at, name] of moments) {
    const due = start + (at * 1000) / SCALE;
    await wait(Math.max(0, due - Date.now()));
    await shot(at, name);
  }
} else {
  // Clear every Stage before this Cabinet with the developer key C: each
  // clear writes a Save naming the next Stage.
  for (let c = 1; c < cabinet; c++) {
    for (let s = 0; s < 2; s++) {
      if (!(await startStage(c, s))) throw new Error(`could not start Stage ${c}-${s + 1}`);
      const next = s === 0 ? { cabinet: c - 1, stage: 1 } : { cabinet: c, stage: 0 };
      for (let tries = 0; tries < 10; tries++) {
        const v = await save();
        if (v && v.cabinet === next.cabinet && v.stage === next.stage) break;
        await tap("KeyC");
        await wait(400);
      }
    }
  }
  if (!(await startStage(cabinet, 0))) throw new Error(`could not start Stage ${cabinet}-1`);
  let moved = cabinet !== 2 && !arena;
  for (const [at, name] of moments) {
    for (;;) {
      const k = await clock();
      if (k && k.cabinet === cabinet - 1 && k.seconds >= at) break;
      await wait(30);
    }
    await shot(at, name);
    if (!moved) {
      // The maze and the arena wait for the Hero's first move.
      await page.keyboard.down("ArrowUp");
      await wait(100);
      await page.keyboard.up("ArrowUp");
      moved = true;
    }
  }
}
await browser.close();
if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}
console.log(`Gallery screenshots in ${out}`);
