/**
 * Records seeded games from the TypeScript version, for the Rust test to match.
 *   bun tests/trace.ts ../lantern-coast > tests/trace.txt
 */
import { resolve } from "node:path";

let state = 0;
Math.random = () => { // mulberry32, the same generator as src/world.rs
  state = (state + 0x6d2b79f5) | 0;
  let t = state;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const { World } = await import(resolve(process.argv[2], "src/world.ts"));

const out: string[] = [];
for (let seed = 1; seed <= 20; seed++) {
  state = seed;
  const w = new World(() => {});
  w.reset();
  w.phase = "play";
  for (let frame = 1; frame <= 36_000; frame++) {
    if (frame % (20 + seed * 2) === 0 && w.meteors.length) {
      const m = w.meteors.reduce((a: any, b: any) => (b.y > a.y ? b : a));
      w.fire(m.x + m.vx * 0.9, m.y + m.vy * 0.9);
    }
    w.update(1 / 60);
    const over = w.phase === "over";
    if (frame % 60 && !over) continue;
    const add = (xs: any[], f: (x: any) => number) => xs.reduce((a, x) => a + f(x), 0);
    out.push([
      seed, frame, w.score, w.wave, w.meteors.length, w.flares.length, w.blooms.length, w.sparks.length,
      add(w.towers, (t) => t.ammo), add(w.homes, (h) => +h.alive),
      add(w.meteors, (m) => m.x + m.y) + add(w.flares, (f) => f.x + f.y) + add(w.blooms, (b) => b.x + b.y + b.r) + add(w.sparks, (s) => s.x + s.y),
    ].join(" "));
    if (over) break;
  }
}
console.log(out.join("\n"));
