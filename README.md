# Snake

A simple, classic grid Snake game built with Rust and macroquad. All visuals
are drawn procedurally (no image or font assets).

## Play

```
cargo run
```

- **Arrow keys / WASD** — steer
- **Enter / Space / arrow key** — start from the title screen
- **P / Escape** — pause and resume
- **R** — restart
- **Enter / Space** — play again after game over or win

Eat the red apples to grow by one cell and score 10 points each. Every apple
also makes the snake a little faster. Hit a wall or your own body and the game
ends; the tail cell you are just leaving is safe to move into. Fill all
400 cells to win.

## Other modes

```
cargo run -- --screenshot shots/frame.png
cargo run -- --self-test shots/check.json
```

- `--screenshot <png>`: opens the window unobtrusively (no focus, behind other
  windows on Windows), plays a short scripted demo run, draws 120 frames,
  saves the window picture as a PNG and exits.
- `--self-test <json>`: starts a game like a player, script-drives the snake
  and writes a pass/fail report for `move`, `act` and `hud` steps.

## Build notes

The machine this was built on had no MSVC linker, so the project pins the
GNU Rust toolchain (`rust-toolchain.toml`) and points the linker at a portable
w64devkit install (`.cargo/config.toml`). `cargo build` needs those in place.
