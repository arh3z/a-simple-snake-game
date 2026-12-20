# Snake

**[Play in your browser](https://arh3z.github.io/a-simple-snake-game/)** · [Download for Windows](https://github.com/arh3z/a-simple-snake-game/releases)

<!-- GIF of a run goes here: record it with the game running and save it as docs/play.gif -->

A classic Snake on a 20 × 20 grid, built in Rust with [macroquad](https://macroquad.rs).
Every visual and every sound is drawn or generated in code; the game ships no image or audio files.

## Controls

| Action | Keys |
| --- | --- |
| Steer | Arrow keys or W A S D |
| Start | Enter, Space, or an arrow key on the title screen |
| Pause / resume | P or Escape |
| Restart | R |
| Play again after game over | Any key except M |
| Mute / unmute | M |

The full rules are in [MECHANICS.md](MECHANICS.md).

## Structure

The rules live in a crate with no dependencies, so they can be tested without a window
and cannot depend on drawing code by accident.

```mermaid
flowchart LR
    game["snake (src/)<br/>window, app, input, view, fx, audio"] --> core["snake-core (core/)<br/>rules, world, rng"]
```

## Technical decisions

- **Two crates, not one.** `snake-core` has no dependencies. The compiler enforces that the
  rules never touch the screen, and their tests run in milliseconds without opening a window.
- **Everything is procedural.** The art, the icon and the three sounds are generated in code.
  `build.rs` draws the same icon into `snake.exe`, so Explorer shows it too. There are no assets to
  load, which keeps the web build small and the repository tiny.
- **Screenshots as regression tests.** `cargo run -- --gallery <folder>` writes one PNG per
  screen. Identical hashes between two versions mean nothing visible changed.

## Build and test

Requires a recent stable Rust toolchain.

```
cargo run                 # play
cargo test --workspace    # rules, a full scripted game, and small unit tests
cargo run -- --gallery shots/new
```

To build the web version:

```
rustup target add wasm32-unknown-unknown
RUSTFLAGS="-C link-arg=--allow-undefined" cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/snake.wasm web/
python -m http.server 8000 --directory web
```

## How AI was used

The project was built with Claude, an AI assistant, in phases. Each phase had a written
task list and acceptance checks in [`context/`](context/): the plan, the specification with
the expected numbers, the decisions, and a status file that the next session reads first.
Every phase was checked before it was merged (formatting, lints, tests and the screenshot
comparison).
