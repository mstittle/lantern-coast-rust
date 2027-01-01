# Compared with the TypeScript version

Measured on 1 January 2027 on a Linux machine, with headless Chrome and no
graphics card. Expect other numbers on other machines; the proportions matter more.

| | TypeScript | Rust + macroquad |
| --- | --- | --- |
| Page size | 23 KB | 673 KB (about 258 KB compressed) |
| Work per frame | about 0.4 ms | about 0.6 ms |
| Rebuild after a change | 0.1 s | 4 to 5 s |
| Code, without tests | about 680 lines | about 1,110 lines |
| Desktop app | No | Yes, about 1 MB |

A frame at 60 frames a second has 16.7 ms, so the speed difference cannot be felt.

## The same

- **Rules:** `cargo test` replays 20 games recorded from the TypeScript version
  and compares score, wave, flares left and positions once per game second.
- **Look, controls and sounds:** written to match, and the look was compared side by
  side in the browser.

## Different

- The browser gives the TypeScript version its text, buttons and sound. Here the
  game draws or synthesizes them, which is most of the extra code.
- Screen readers can read the TypeScript version's score and cards, but not this
  version's, because they are only pixels.
- This version keeps its 4:3 shape in short browser windows, where the TypeScript
  version stretches.

## Which to use

TypeScript suits the browser better: it is smaller, quicker to change and more
accessible. Rust is worth it for a desktop app, or for learning the language.
