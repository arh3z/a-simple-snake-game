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
- The tick after `n` apples is `0.065 + 0.075 × 0.985^n` seconds. It drops quickly at first and
  never reaches 0.065 s: 0.1188 s after 22 apples, 0.0815 s after 100, 0.0652 s after 397.
- Between two cells the snake slides: only the head and the tail move; the body stays on its cells.
- Direction keys are queued, up to 2 deep. Each queued turn is applied on one tick.
- Pressing the opposite direction of the current one is ignored.
- Pressing the direction the snake is already moving is ignored.
- A third turn while the queue is full is dropped.

## Scoring and growth

- Each apple: +10 points and +1 cell of length.
- `BEST` is the highest score reached. It is saved to `best.txt` each time it grows, and loaded
  on the next start (see below). A missing or damaged file counts as 0.
- The HUD shows `LENGTH` (cells) and `SPEED` (base tick divided by current tick, one decimal).

## Collisions and end of game

- **Wall:** leaving the board ends the game ("YOU HIT THE WALL").
- **Self:** moving into the body ends the game ("YOU BIT YOURSELF").
- **Tail rule:** moving into the cell the tail is leaving on the same tick is safe, unless
  the snake is growing that tick.
- **Win:** when the snake fills all 400 cells, the game is won.
- After a crash or a win the board stays on screen for 0.6 s before the panel. Enter does
  nothing during those 0.6 s; R restarts.
- On death, a red flash fades over 0.35 s and 22 particles burst from the head. Winning shows
  a gold flash of the same length.
- Eating shows a green flash of 0.12 s and 14 particles.

## Sound and best score

- Three sounds are made in code: a blip when eating, a falling tone when the game ends, and a
  rising arpeggio when winning. `M` mutes and unmutes them. If a sound cannot load, the game
  runs without it.
- The best score is kept in `%APPDATA%\snake\best.txt` on Windows and in
  `~/.local/share/snake/best.txt` on other systems.

## Flow

1. **Title:** press Enter, Space or an arrow key to start.
2. **Playing:** steer, eat apples, avoid collisions.
3. **Paused:** P or Escape toggles pause. R restarts from the pause.
4. **Crash or win:** the board stays for 0.6 s, then the game-over or won panel.
5. **Game over:** any key except M starts a new run. **Won:** Enter, Space or R does.

## Controls

| Action | Keys |
| --- | --- |
| Steer | Arrow keys or W A S D |
| Start | Enter, Space, or an arrow key on the title screen |
| Pause / resume | P or Escape |
| Restart | R |
| Mute or unmute sound | M |
| Play again after game over | Any key except M |
| Play again after a win | Enter, Space or R |
| Quit | Close the window |
