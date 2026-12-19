# Snake: game sheet

## Board

- Grid of 20 × 20 cells. Each cell is 30 px; the board is drawn with origin (30, 100).
- Fixed window of 660 × 760 px. A 100 px HUD sits above the board and a footer
  with control hints sits below it.
- The snake starts with 3 cells, head at (10, 10), moving right.
- One apple is on the board at a time, placed on a random empty cell (never on the snake).

## Movement

- The whole snake advances one cell per tick.
- Base tick: 0.140 s per cell.
- Each apple eaten shortens the tick by 0.0035 s. The tick never goes below 0.065 s.
- Direction keys are queued, up to 2 deep. Each queued turn is applied on one tick.
- Pressing the opposite direction of the current one is ignored.
- Pressing the direction the snake is already moving is ignored.
- A third turn while the queue is full is dropped.

## Scoring and growth

- Each apple: +10 points and +1 cell of length.
- `BEST` is the highest score reached since the game was opened. Restarting keeps it.
- The HUD shows `LENGTH` (cells) and `SPEED` (base tick divided by current tick, one decimal).

## Collisions and end of game

- **Wall:** leaving the board ends the game ("YOU HIT THE WALL").
- **Self:** moving into the body ends the game ("YOU BIT YOURSELF").
- **Tail rule:** moving into the cell the tail is leaving on the same tick is safe, unless
  the snake is growing that tick.
- **Win:** when the snake fills all 400 cells, the game is won.
- On death, a red flash lasts 0.35 s and 22 particles burst from the head.
- Eating shows a green flash of 0.12 s and 14 particles.

## Flow

1. **Title:** press Enter, Space or an arrow key to start.
2. **Playing:** steer, eat apples, avoid collisions.
3. **Paused:** P or Escape toggles pause. R restarts from the pause.
4. **Game over or won:** Enter, Space or R starts a new run.

## Controls

| Action | Keys |
| --- | --- |
| Steer | Arrow keys or W A S D |
| Start | Enter, Space, or an arrow key on the title screen |
| Pause / resume | P or Escape |
| Restart | R |
| Play again after game over or win | Enter, Space or R |
| Quit | Close the window |
