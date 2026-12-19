# Snake

A simple, classic grid Snake game built with Rust and macroquad. All visuals
are drawn procedurally (no image or font assets).

## Play

```
cargo run
```

- **Arrow keys / WASD**: steer
- **Enter / Space / arrow key**: start from the title screen
- **P / Escape**: pause and resume
- **R**: restart a run while playing, paused, or on the game-over and win screens
- **Enter / Space**: play again after game over or win
- **M**: mute or unmute the sound

Eat the red apples to grow by one cell and score 10 points each. Every apple
also makes the snake a little faster, and the best score is saved between runs. Hit a wall or your own body and the game
ends. Fill all 400 cells to win. The full rules are in [MECHANICS.md](MECHANICS.md).

## `--gallery`

```
cargo run -- --gallery shots/new
```

- `--gallery <folder>`: draws the title, playing, paused, game-over and win
  screens and saves each one as a PNG in the folder. Each frame is
  deterministic, so the output can be compared between runs.

## Tests

```
cargo test
```
