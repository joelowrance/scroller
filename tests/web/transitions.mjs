// Captures the 1 -> 2, 2 -> 3 and 3 -> 4 Cabinet Transitions in headless Chromium
// for slow sheets. `?transition_time_scale` slows each Transition down, so
// stills taken as fast as the browser allows land a fraction of a game
// second apart. Each still's name carries its game time in milliseconds
// (wall time since the Transition began, times the scale). Stages are
// skipped with the developer key C.
//
// With PERF=1 it takes no stills: it plays each Transition at full speed in
// a small window with the 60 Hz cap lifted, samples requestAnimationFrame
// intervals, and prints frame-time percentiles (as tests/web/perf.mjs does
// for Stages). Compare runs on the same machine, close in time.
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

const PERF = Boolean(process.env.PERF);
const SCALE = PERF ? 1 : Number(process.env.SCALE ?? 0.05);
// Long enough for a 7.5 s Transition and the Stage Card's first frame.
const GAME_SECONDS = 8.0;

const errors = [];
const browser = await chromium.launch({
  args: [
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--ignore-gpu-blocklist",
    ...(PERF ? ["--disable-frame-rate-limit", "--disable-gpu-vsync"] : []),
  ],
});
const viewport = PERF ? { width: 320, height: 240 } : { width: 960, height: 720 };
const context = await browser.newContext({ viewport });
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

// Frame-time percentiles of the intervals sampled in the page.
const report = async (name) => {
  const frames = await page.evaluate(() => window.__frames.splice(0));
  frames.sort((a, b) => a - b);
  const at = (q) => frames[Math.min(frames.length - 1, Math.floor(q * frames.length))].toFixed(1);
  console.log(`${name}: ${frames.length} frames, p50 ${at(0.5)} ms, p95 ${at(0.95)} ms, p99 ${at(0.99)} ms, max ${at(1)} ms`);
};

// Clears the Stage (developer key C), starting the Transition, and takes
// stills until it is over (or, with PERF, samples frame times).
const capture = async (name) => {
  if (PERF) {
    await page.evaluate(() => {
      const sampling = Array.isArray(window.__frames);
      window.__frames = [];
      if (sampling) return;
      let last = performance.now();
      const tick = (now) => {
        window.__frames.push(now - last);
        last = now;
        requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    });
  }
  await page.keyboard.down("KeyC");
  const began = Date.now();
  await wait(100);
  await page.keyboard.up("KeyC");
  if (PERF) {
    await wait(GAME_SECONDS * 1000 - 600);
    await report(name);
    return;
  }
  for (;;) {
    const game = (Date.now() - began) * SCALE;
    if (game > GAME_SECONDS * 1000) break;
    await page.screenshot({ path: `${out}/${name}-${String(Math.round(game)).padStart(5, "0")}.png` });
  }
};

// QUERY adds flags to the URL, such as `&gallery`.
const url = `${base}?debug&transition_time_scale=${SCALE}${process.env.QUERY ?? ""}`;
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
await wait(1000);
await tap("Space"); // play 3-1
await wait(1200);
await tap("KeyC"); // clear 3-1
await wait(800);
await tap("Space"); // play 3-2
await wait(1200);
await capture("3to4");

await browser.close();
if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}
console.log(`Stills in ${out}`);
