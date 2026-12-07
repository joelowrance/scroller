// Captures the 1 -> 2 and 2 -> 3 Cabinet Transitions in headless Chromium
// for slow sheets. `?transition_time_scale` slows each Transition down, so
// stills taken as fast as the browser allows land a fraction of a game
// second apart. Each still's name carries its game time in milliseconds
// (wall time since the Transition began, times the scale). Stages are
// skipped with the developer key C.
//
// Usage: node transitions.mjs <base-url> <screenshot-dir>
// Run by scripts/transitions-web.sh, which also lays the stills out as sheets.
import { mkdir } from "node:fs/promises";
import { chromium } from "playwright";

const [base, out] = process.argv.slice(2);
if (!base || !out) {
  console.error("usage: node transitions.mjs <base-url> <screenshot-dir>");
  process.exit(2);
}
await mkdir(out, { recursive: true });

const SCALE = Number(process.env.SCALE ?? 0.05);
// Long enough for a 6 s Transition and the Stage Card's first frame.
const GAME_SECONDS = 6.4;

const errors = [];
const browser = await chromium.launch({
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
});
const context = await browser.newContext({ viewport: { width: 960, height: 720 } });
const page = await context.newPage();
page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
page.on("pageerror", (e) => errors.push(e.message));

const wait = (ms) => page.waitForTimeout(ms);
const tap = async (key) => {
  await page.keyboard.down(key);
  await wait(150);
  await page.keyboard.up(key);
  await wait(250);
};

// Clears the Stage (developer key C), starting the Transition, and takes
// stills until it is over.
const capture = async (name) => {
  await page.keyboard.down("KeyC");
  const began = Date.now();
  await wait(100);
  await page.keyboard.up("KeyC");
  for (;;) {
    const game = (Date.now() - began) * SCALE;
    if (game > GAME_SECONDS * 1000) break;
    await page.screenshot({ path: `${out}/${name}-${String(Math.round(game)).padStart(5, "0")}.png` });
  }
};

const url = `${base}?debug&transition_time_scale=${SCALE}`;
await page.goto(url);
await page.waitForSelector("#loading", { state: "detached", timeout: 60_000 });
await page.click("#game");
await wait(500);
await tap("Space"); // NEW RUN
await wait(500);
await tap("Space"); // play 1-1
await wait(800);
await tap("KeyC"); // clear 1-1
await wait(800);
await tap("Space"); // play 1-2
await wait(1200);
await capture("1to2");
await wait(1000);
await tap("Space"); // play 2-1
await wait(1200);
await tap("KeyC"); // clear 2-1
await wait(800);
await tap("Space"); // play 2-2
await wait(1200);
await capture("2to3");

await browser.close();
if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}
console.log(`Stills in ${out}`);
