// Plays both Stages of one Cabinet unattended in headless Chromium, with the
// invincible Hero and the game sped up, and fails unless both clear in about
// their designed time with no page or console errors. Screenshots the start,
// middle and end of each Stage. Earlier Cabinets are skipped with the
// developer key C (clear Stage).
//
// Progress is read from the game's own Stage clock (`scroller.debug.stage`,
// written by the gameplay kit while debug_keys is on), so a slow browser
// that can't keep up with the time scale doesn't fail the test.
//
// Cabinet 2 is also played with `snap`: the game holds still at each
// Pressure step and at the first bolt that kills in each Stage
// (src/cabinets/maze/snaps.rs), and this test screenshots each held frame
// (stages-2-1-alarm.png, ... stages-2-2-arc.png) and lets it go. Cabinet 3
// does the same at the first surge, the Blowout and a Reeler's drag in each
// Stage (src/cabinets/arena/snaps.rs: stages-3-1-surge.png and so on); only
// the surge is sure to come.
//
// Usage: node stages.mjs <base-url> <screenshot-dir> <cabinet 1-4>
// STAGES_QUERY adds to the URL's query, e.g. STAGES_QUERY=gallery.
// Run by scripts/smoke-web.sh (every Cabinet with Stages) and
// scripts/stages-web.sh (one Cabinet).
import { mkdir } from "node:fs/promises";
import { chromium } from "playwright";

const [base, out, cabinetArg] = process.argv.slice(2);
const cabinet = Number(cabinetArg);
if (!base || !out || !(cabinet >= 1 && cabinet <= 4)) {
  console.error("usage: node stages.mjs <base-url> <screenshot-dir> <cabinet 1-4>");
  process.exit(2);
}
await mkdir(out, { recursive: true });

const SCALE = 8;
// Longest a Stage may be designed to last (docs/DESIGN.md: 2-2.5 minutes).
const MAX_STAGE_SECONDS = 150;
// One long frame (up to 2 game seconds at 8x) may overshoot the end.
const SECONDS_SLACK = 3;
// Score a Stage clear must have reached, where a Cabinet pays a clear bonus.
// Cabinet 2 has no scroll (its progress is Nodes put out) and Cabinet 3's
// progress is arenas cleared (its pace band is checked on the model by
// src/cabinets/arena/stage_checks.rs), so their autopilot pace in the
// browser says nothing about the designed time: their clear times are not
// checked.
const CHECK_TIME = cabinet !== 2 && cabinet !== 3;
const CLEAR_BONUS = { 1: 3000, 2: 3000 };

const failures = [];
const fail = (msg) => {
  failures.push(msg);
  console.error(`FAIL: ${msg}`);
};

const browser = await chromium.launch({
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
});
const page = await (await browser.newContext({ viewport: { width: 960, height: 720 } })).newPage();
page.on("console", (m) => m.type() === "error" && fail(`console error: ${m.text()}`));
page.on("pageerror", (e) => fail(`page error: ${e.message}`));

const wait = (ms) => page.waitForTimeout(ms);
const tap = async (key) => {
  await page.keyboard.down(key);
  await wait(150);
  await page.keyboard.up(key);
  await wait(250);
};
const read = (key) =>
  page.evaluate((k) => JSON.parse(localStorage.getItem(`scroller.${k}`) ?? "null"), key);
const save = () => read("save");
const clock = () => read("debug.stage");
const shot = (name) => page.screenshot({ path: `${out}/stages-${name}.png` });
// Cabinet 2's held frames: each is screenshotted once, then let go.
const SNAPS = cabinet === 2 || cabinet === 3;
// The held frames each Stage must show. Cabinet 3's Blowout and Reeler
// drag are screenshotted when they happen, but whether the autopilot sets
// the Blowout off, or a Reeler gets to a Stray, varies from run to run, so
// only their absence is reported.
const SNAP_NAMES = {
  2: ["alarm", "lockdown", "meltdown", "arc"],
  3: ["surge"],
}[cabinet];
const SNAPS_IF_SEEN = { 3: ["blowout", "reeler"] }[cabinet] ?? [];
const snapped = new Set();
const serviceSnap = async () => {
  if (!SNAPS) return;
  const s = await read("debug.snap");
  if (!s) return;
  const c = await clock();
  const name = `${cabinet}-${(c?.stage ?? 0) + 1}-${s.what}`;
  if (!snapped.has(name)) {
    snapped.add(name);
    await shot(name);
  }
  await page.evaluate(() => localStorage.removeItem("scroller.debug.snap"));
};
// Waits until the game itself has scrolled `fraction` of this Cabinet's
// Stage `stage` (0-based), however fast or slow the browser runs it.
const reach = async (stage, fraction, timeoutMs) => {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const c = await clock();
    if (c && c.cabinet === cabinet - 1 && c.stage === stage && c.progress >= fraction) return c;
    await serviceSnap();
    await wait(100);
  }
  return null;
};
// The Save a clear of Cabinet `c`'s (1-based) Stage `s` (0-based) writes:
// the next Stage of that Cabinet, or the first of the next. The last Stage
// of the Run has none.
const nextSave = (c, s) =>
  s === 0 ? { cabinet: c - 1, stage: 1 } : c < 4 ? { cabinet: c, stage: 0 } : null;
const isSave = (v, want) => v && want && v.cabinet === want.cabinet && v.stage === want.stage;
// Presses A until Cabinet `c`'s Stage `s` is playing, as the game's Stage
// clock shows, so Stage Cards and Cabinet Transitions of any length are
// waited out rather than timed.
const startStage = async (c, s) => {
  for (let tries = 0; tries < 60; tries++) {
    const k = await clock();
    if (k && k.cabinet === c - 1 && k.stage === s) return true;
    await tap("Space");
    await wait(350);
  }
  return false;
};

try {
  // The autopilot plays the Cabinets with no scroll to wait out (2 and 3).
  const extra =
    (process.env.STAGES_QUERY ? `&${process.env.STAGES_QUERY}` : "") + (SNAPS ? "&snap" : "");
  await page.goto(`${base}?debug&invincible&autopilot&time_scale=${SCALE}${extra}`);
  await page.waitForSelector("#loading", { state: "detached", timeout: 60_000 });
  await page.click("#game");
  await wait(500);
  await tap("Space"); // NEW RUN
  await wait(500);

  // Skip the earlier Cabinets with the developer key C (clear Stage).
  for (let c = 1; c < cabinet; c++) {
    for (let s = 0; s < 2; s++) {
      if (!(await startStage(c, s))) throw new Error(`could not start Stage ${c}-${s + 1} to skip it`);
      for (let tries = 0; tries < 10 && !isSave(await save(), nextSave(c, s)); tries++) {
        await tap("KeyC");
        await wait(400);
      }
    }
  }

  for (let i = 0; i < 2; i++) {
    const name = `${cabinet}-${i + 1}`;
    if (!(await startStage(cabinet, i))) {
      fail(`Stage ${name} did not start`);
      await shot(`${name}-stuck`);
      break;
    }
    // Hold fire, so the screenshots show the Hero shooting.
    await page.keyboard.down("KeyZ");
    // Generous: the browser may run well below the requested speed.
    const budget = ((MAX_STAGE_SECONDS * 3) / SCALE) * 1000 + 30_000;
    let stuck = false;
    for (const [fraction, label] of [[0.02, "start"], [0.5, "middle"], [0.97, "end"]]) {
      if (!(await reach(i, fraction, budget))) {
        fail(`Stage ${name} never reached ${label} (${fraction})`);
        stuck = true;
        break;
      }
      await shot(`${name}-${label}`);
      if (label === "start" && (await save())) {
        fail(`Stage ${name}: the Save was not used up when the Stage began`);
      }
    }
    const end = stuck ? null : await reach(i, 1.0, budget);
    await page.keyboard.up("KeyZ");
    const want = nextSave(cabinet, i);
    let cleared = end !== null && want === null;
    for (let n = 0; n < 50 && end && want; n++) {
      const s = await save();
      if (s && s.cabinet === want.cabinet && s.stage === want.stage) {
        cleared = true;
        break;
      }
      await serviceSnap();
      await wait(100);
    }
    if (!cleared) {
      fail(`Stage ${name} did not clear`);
      await shot(`${name}-stuck`);
      break;
    }
    const seconds = end.seconds.toFixed(1);
    const designed = end.designed.toFixed(1);
    console.log(`Stage ${name} cleared after ${seconds} game seconds (designed: ${designed})`);
    if (CHECK_TIME && Math.abs(end.seconds - end.designed) > SECONDS_SLACK) {
      fail(`Stage ${name} took ${seconds} game seconds, not about ${designed}`);
    }
    await wait(600);
    await shot(`${name}-cleared`);
    const bonus = CLEAR_BONUS[cabinet];
    if (i === 0 && bonus && (await save()).score < bonus) {
      fail(`Stage ${name}: no Stage clear bonus in the score`);
    }
  }
} catch (e) {
  fail(`flow did not finish: ${e.message}`);
  await shot(`${cabinet}-failure`).catch(() => {});
}

if (SNAPS) {
  for (let i = 1; i <= 2; i++) {
    for (const what of SNAP_NAMES) {
      if (!snapped.has(`${cabinet}-${i}-${what}`)) fail(`no held frame for Stage ${cabinet}-${i} ${what}`);
    }
    for (const what of SNAPS_IF_SEEN) {
      if (!snapped.has(`${cabinet}-${i}-${what}`)) console.log(`(no ${what} in Stage ${cabinet}-${i} this run)`);
    }
  }
}
await browser.close();
if (failures.length > 0) {
  console.error(`Stage test FAILED (${failures.length} problem${failures.length === 1 ? "" : "s"}).`);
  process.exit(1);
}
console.log(`Both Cabinet ${cabinet} Stages cleared unattended.`);
