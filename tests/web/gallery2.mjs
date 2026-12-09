// Plays Cabinet 2's debug enemy gallery (assets/stages/road-gallery.ron) in
// headless Chromium, the autopilot driving an invincible Kestrel down it, and
// screenshots the drive, for review. Not part of the smoke test.
// Usage: node gallery2.mjs <base-url> <screenshot-dir>
// Normally run through `scripts/gallery-web.sh 2`.
import { mkdir } from "node:fs/promises";
import { chromium } from "playwright";

const [base, out] = process.argv.slice(2);
if (!base || !out) {
  console.error("usage: node gallery2.mjs <base-url> <screenshot-dir>");
  process.exit(2);
}
await mkdir(out, { recursive: true });

const SCALE = 2;
// `gallery` swaps every Cabinet's first Stage for its gallery; Cabinet 1's
// is skipped with the developer key C (clear Stage).
const url = `${base}?debug&gallery&invincible&autopilot&time_scale=${SCALE}`;
// Real seconds between screenshots, and the most to take.
const EVERY_MS = 1000;
const MAX_SHOTS = 60;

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
// Presses A until Cabinet `c`'s (1-based) Stage `s` (0-based) is playing.
const startStage = async (c, s) => {
  for (let tries = 0; tries < 60; tries++) {
    const k = await clock();
    if (k && k.cabinet === c - 1 && k.stage === s) return true;
    await tap("Space");
    await wait(350);
  }
  return false;
};

let reached = false;
try {
  await page.goto(url);
  await page.waitForSelector("#loading", { state: "detached", timeout: 60_000 });
  await page.click("#game");
  await wait(500);
  await tap("Space"); // NEW RUN
  await wait(500);
  for (let s = 0; s < 2; s++) {
    if (!(await startStage(1, s))) throw new Error(`could not start Stage 1-${s + 1} to skip it`);
    for (let tries = 0; tries < 10; tries++) {
      const save = await read("save");
      if (save && (s === 0 ? save.stage === 1 : save.cabinet === 1)) break;
      await tap("KeyC");
      await wait(400);
    }
  }
  if (!(await startStage(2, 0))) throw new Error("the gallery did not start");
  for (let i = 0; i < MAX_SHOTS; i++) {
    const k = await clock();
    const pct = Math.round((k?.progress ?? 0) * 100);
    await page.screenshot({ path: `${out}/${String(i).padStart(2, "0")}-${pct}pct.png` });
    if (k && k.progress >= 1) {
      reached = true;
      break;
    }
    await wait(EVERY_MS);
  }
  if (!reached) errors.push("the Kestrel never reached the finish gantry");
} catch (e) {
  errors.push(`flow did not finish: ${e.message}`);
}
await browser.close();
if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}
console.log(`Gallery screenshots in ${out}`);
