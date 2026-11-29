// Ghost gamepad connected, in the game's web build: a paired
// controller that is switched off. It reports neutral when the page opens,
// then its stick hard left and its D-pad right held, never changing again
// (#90). (A pad stuck from its very first report never reaches the game:
// the browser backend only passes on changes.) The keyboard
// must still steer the Wren in Stage 1-1: arrows and WASD, both ways.
// With `stick`, the ghost holds only its stick left, so nothing cancels it
// and the Wren must not be dragged left whenever no key is held (#90,
// reopened).
// Both variants load ?debug&invincible so the Wren can't die (input.rs ignores
// debug_keys): on a slow machine the Stage's first wave hit it mid-check, and
// the respawn fly-in read as keys not moving it (#94).
// Usage: node ghostpad.mjs <base-url> <screenshot-dir> [stick]
// Run by scripts/smoke-web.sh.
import { mkdir } from "node:fs/promises";
import { chromium } from "playwright";

const [url, out, variant = "both"] = process.argv.slice(2);
if (!url || !out) {
  console.error("usage: node ghostpad.mjs <base-url> <screenshot-dir>");
  process.exit(2);
}
await mkdir(out, { recursive: true });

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
await page.addInitScript((stickOnly) => {
  const button = (pressed) => ({ pressed, touched: pressed, value: pressed ? 1 : 0 });
  // Standard mapping: button 15 is D-pad right, axis 0 the left stick's x.
  const pad = {
    id: "ghost pad",
    index: 0,
    connected: true,
    mapping: "standard",
    timestamp: 0,
    axes: [0, 0, 0, 0],
    buttons: Array.from({ length: 17 }, () => button(false)),
    vibrationActuator: null,
  };
  window.ghostPad = () => {
    pad.axes[0] = -1;
    if (!stickOnly) pad.buttons[15] = button(true);
  };
  navigator.getGamepads = () => [pad, null, null, null];
  window.addEventListener("load", () => {
    const e = new Event("gamepadconnected");
    e.gamepad = pad;
    window.dispatchEvent(e);
  });
}, variant === "stick");

const wait = (ms) => page.waitForTimeout(ms);
const tap = async (key) => {
  await page.keyboard.down(key);
  await wait(150);
  await page.keyboard.up(key);
  await wait(250);
};
const hold = async (key, ms) => {
  await page.keyboard.down(key);
  await wait(ms);
  await page.keyboard.up(key);
  await wait(100);
};
// The Wren's x on screen: the leftmost pixel of its orange engine flame in
// the play area, found by decoding a screenshot in the page.
let n = 0;
const wrenX = async (name) => {
  n += 1;
  const png = await page.screenshot({ path: `${out}/ghostpad-${variant}-${n}-${name}.png` });
  return page.evaluate(async (data) => {
    const img = new Image();
    img.src = `data:image/png;base64,${data}`;
    await img.decode();
    const c = document.createElement("canvas");
    [c.width, c.height] = [img.width, img.height];
    const g = c.getContext("2d");
    g.drawImage(img, 0, 0);
    const px = g.getImageData(0, 0, c.width, c.height).data;
    let best = null;
    // Below the HUD, above the bomb stock.
    for (let y = 45; y < c.height - 60; y++) {
      for (let x = 0; x < c.width; x++) {
        const i = (y * c.width + x) * 4;
        const [r, gr, b] = [px[i], px[i + 1], px[i + 2]];
        if (r > 200 && gr > 120 && gr < 200 && b < 80 && (best === null || x < best)) best = x;
      }
    }
    return best;
  }, png.toString("base64"));
};

try {
  await page.goto(`${url}?debug&invincible`);
  await page.waitForSelector("#loading", { state: "detached", timeout: 60_000 });
  await page.click("#game");
  await wait(1000);
  await page.evaluate(() => window.ghostPad());
  await wait(500);
  await tap("Space"); // NEW RUN
  await wait(500);
  await tap("Space"); // play 1-1
  await wait(3000); // the Wren flies in
  const start = await wrenX("start");
  await wait(1200);
  const idle = await wrenX("idle");
  if (start === null || idle === null) throw new Error("the Wren is not on screen");
  if (Math.abs(idle - start) > 12) fail(`the ghost pad alone moved the Wren from x ${start} to ${idle}`);
  // The fly-in ends at x 126; a ghost the game took for a live stick drags
  // the Wren to the left edge instead.
  if (idle < 60) fail(`the ghost pad dragged the Wren to x ${idle} before any key`);
  let at = idle;
  // Fire throughout, so the first wave doesn't take the Wren out mid-check.
  await page.keyboard.down("KeyZ");
  for (const [key, sign] of [["ArrowRight", 1], ["ArrowLeft", -1], ["KeyD", 1], ["KeyA", -1]]) {
    await hold(key, 1000);
    const now = await wrenX(key);
    // At 100 px/s on a 320 px canvas shown at 3x, a second moves ~300 px.
    if (now === null || (now - at) * sign < 120) fail(`${key} moved the Wren from x ${at} to ${now}`);
    at = now ?? at;
    // Let go: the Wren stays put, not dragged back by the ghost (#90).
    await wait(600);
    const after = await wrenX(`${key}-released`);
    if (after === null || Math.abs(after - at) > 12) fail(`after ${key} the Wren drifted from x ${at} to ${after}`);
    at = after ?? at;
  }
  await page.keyboard.up("KeyZ");
} catch (e) {
  fail(`flow did not finish: ${e.message}`);
}

await browser.close();
if (failures.length > 0) {
  console.error(`Ghost pad check FAILED (${failures.length} problem${failures.length === 1 ? "" : "s"}).`);
  process.exit(1);
}
console.log("Ghost pad check passed.");
