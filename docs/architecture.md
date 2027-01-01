# Architecture

The rules live in one module that knows nothing about drawing, input or sound.
Everything else reads from it or calls into it.

```mermaid
flowchart LR
  input[Mouse, touch, keys] --> main[main.rs: frame loop]
  main -->|fire, update| world[world.rs: state and rules]
  config[config.rs: numbers] --> world
  world -->|events| main
  main -->|events| audio[audio.rs: sounds]
  main -->|best score, snapshot| host[host.rs: storage]
  world -->|read only| render[render.rs: scene]
  world -->|read only| ui[ui.rs: score and cards]
  render --> view[view.rs: scaling, text, shapes]
  ui --> view
```

| File | What it does |
| --- | --- |
| `src/main.rs` | Window, controls and the frame loop |
| `src/world.rs` | Game state and rules, and the tests |
| `src/config.rs` | Sizes, positions, scoring and the difficulty curve |
| `src/render.rs` | Draws the scene |
| `src/cat.rs` | The tuxedo cat who keeps the lighthouses; for show, with no effect on the rules |
| `src/ui.rs` | Score line, and the start, pause and game-over card |
| `src/view.rs` | Fits the game to the window; text and shape helpers |
| `src/audio.rs` | Sound effects, synthesized at startup |
| `src/host.rs`, `web/host.js` | Best score, and resuming after a page update |
| `web/index.html` | The page around the game |
| `web/vendor/` | Browser glue from miniquad 0.4.11 and quad-snd 0.2.8 |
| `mac/` | The Mac app's icon and details |
| `xtask/` | Build script for the page and the Mac app |
| `tests/trace.ts`, `tests/trace.txt` | Recorded TypeScript games, and the script that records them |

## One frame

1. Work out the scale for the current window size.
2. Read clicks, taps and keys. They press the card's button if a card is showing,
   and fire flares otherwise.
3. `World::update(dt)` moves everything. A step is at most 0.05 seconds, so a
   stall slows the game down instead of skipping ahead.
4. Drain `world.events` to play sounds and save a new best score.
5. Draw the scene, then the score line and card.

The playfield is always 800 x 600 units. `view.rs` scales it to the window and
adds bars at the sides or top when the shape differs. Text is rasterized at its
size on screen, so it stays sharp.

## Phases

| Phase | Meaning | Next |
| --- | --- | --- |
| `Title` | Start card | `Play`, or `Resume` if the page kept a game |
| `Resume` | Welcome-back card, browser only | `Play`, from the start of that wave |
| `Play` | Running, including the 2.6 second break between waves | `Paused`, `Over` |
| `Paused` | Pause card | `Play` |
| `Over` | Game-over card | `Play`, as a new game |

## Where the best score is kept

- Browser: `localStorage`, under `lanternBest`, the same name the TypeScript
  version uses.
- Desktop: a small text file, `.lantern-coast-best`, in your home folder. Delete
  it to reset the score.

## Changing the game

- **Difficulty, scoring or layout:** edit `src/config.rs`.
- **Rules:** edit `src/world.rs`. `cargo test` then fails, because the rules no
  longer match the recorded TypeScript games. If both versions should change, make
  the same change in TypeScript and record the games again, from this folder:

  ```sh
  bun tests/trace.ts ../lantern-coast > tests/trace.txt
  ```

  If this version should go its own way, delete that test.
- **Random numbers:** the world has its own seeded generator, and the test depends
  on the order of its calls. Visual effects outside the world use macroquad's.
- **macroquad version:** it is pinned to 0.4.16. When upgrading, also copy
  `js/gl.js` from the matching miniquad crate to `web/vendor/miniquad.js`, and
  `js/audio.js` from quad-snd to `web/vendor/quad-snd.js`.

## Workarounds to keep

- **`view::seal()`** draws one invisible shape at the end of each batch. Without
  it, miniquad 0.4.11 can turn desktop text into black blocks when a font's glyph
  texture grows.
- **`--allow-undefined`** in `.cargo/config.toml` lets recent Rust versions link
  the browser build, whose functions come from JavaScript at run time.
- **`MACOSX_DEPLOYMENT_TARGET`** in `xtask` makes the Mac app's minimum version
  match `mac/Info.plist`, macOS 11.
