// Screenshots STATIC TIDE's big ships in the enemy gallery (#230): the
// Lamplighter and the Ferry at each damage step, worn down with the F4
// developer key, a Ferry retreating, and both deaths. Not part of the smoke
// test. Serve dist/ (see scripts/gallery-web.sh), then:
// Usage: node wreck.mjs <base-url> <screenshot-dir>
import { mkdir } from "node:fs/promises";
import { chromium } from "playwright";
const [base, out] = process.argv.slice(2);
await mkdir(out, { recursive: true });
const browser = await chromium.launch({
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
});
const page = await (await browser.newContext({ viewport: { width: 960, height: 720 } })).newPage();
const errors = [];
page.on("pageerror", (e) => errors.push(e.message));
page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
const wait = (ms) => page.waitForTimeout(ms);
const tap = async (key) => { await page.keyboard.down(key); await wait(60); await page.keyboard.up(key); };
const clock = () => page.evaluate(() => JSON.parse(localStorage.getItem("scroller.debug.stage") ?? "null"));
const at = async (s) => { for (;;) { const k = await clock(); if (k && k.seconds >= s) return k.seconds; await wait(20); } };
const shot = (name) => page.screenshot({ path: `${out}/${name}.png` });
await page.goto(`${base}?debug&gallery&invincible`);
await page.waitForSelector("#loading", { state: "detached", timeout: 60_000 });
await page.click("#game");
await wait(500);
await tap("Space"); await wait(600);
await tap("Space");
// Lamplighter: hovers from about 31 s.
await at(31.0); await shot("l0-whole");
for (const name of ["l1-cracked", "l2-battered", "l3-wrecked"]) {
  await tap("F4"); await wait(120); await shot(name);
}
await tap("F4");
for (const ms of [40, 120, 250, 400]) { await wait(ms === 40 ? 40 : 100); await shot(`l4-death-${ms}`); }
// Ferry: holding from about 50 s.
await at(52); await shot("f0-whole");
for (const name of ["f1-cracked", "f2-battered", "f3-wrecked"]) {
  await tap("F4"); await wait(400); await shot(name);
}
// Let it leave, then shoot it down mid-retreat.
await at(69.5); await shot("f5-retreat");
await at(71); await shot("f5-retreat-later");
await tap("F4");
for (const n of [1, 2, 3, 4, 5, 6, 7, 8]) { await wait(110); await shot(`f6-death-${n}`); }
await browser.close();
if (errors.length) { console.error(errors.join("\n")); process.exit(1); }
console.log("done");
