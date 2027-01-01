# Lantern Coast, Rust edition

A small missile-defense style game. Meteors fall on a seaside village at night,
and a tuxedo cat helps you launch lantern flares from three lighthouses to burn them up. It is a
port of the TypeScript version in `../lantern-coast` to Rust with
[macroquad](https://github.com/not-fl3/macroquad), and runs as a desktop app and,
through WebAssembly, in the browser.

## How to play

Click or tap the sky to launch a flare from the nearest lighthouse that has any
left. Its glow burns up every meteor it touches, so lead your shots.

| Control | Action |
| --- | --- |
| Click or tap | Fire from the nearest lighthouse |
| A, S, D | Fire at the pointer from the left, middle or right lighthouse |
| P | Pause or resume |
| M | Mute or unmute |
| Enter or Space | Press the button on the card |

- Each lighthouse gets 10 flares per wave. The middle one shoots faster.
- From wave 2, some meteors (the pink ones) split into three.
- A meteor is worth 25 points times the wave number. Clearing a wave adds 100 per
  cottage and 5 per unused flare.
- Lost lighthouses come back with the next wave. Lost cottages do not, and the
  game ends when all six are gone.

## Commands

```sh
cargo run --release     # play as a desktop app
cargo xtask mac         # on a Mac, builds dist/Lantern Coast.app
cargo xtask             # writes dist/index.html, one self-contained page
cargo test              # replays 20 recorded TypeScript games and compares them
```

macroquad needs a recent Rust: 1.75 is too old (`rustup update stable`).
The browser build needs `rustup target add wasm32-unknown-unknown` once.
On Linux, install the ALSA headers first (`libasound2-dev` on Debian and Ubuntu).

The Mac app is built for the kind of Mac you build it on and signed for local
use only. Giving it to other people would need an Apple developer account.

## More

- [docs/architecture.md](docs/architecture.md): how the code fits together, and
  how to change the game safely
- [docs/comparison.md](docs/comparison.md): how this version compares with the
  TypeScript one

The font is Fredoka, under the license in `assets/Fredoka-OFL.txt`. The files in
`web/vendor/` come from miniquad and quad-snd (MIT or Apache-2.0).
