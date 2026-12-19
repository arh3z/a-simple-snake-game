# MECHANICS — Snake

The request was simply **"A simple snake game"** with **no target** to inspect.
`capture/README.md` says: *"No target. Build from the request alone."*
So every number below comes from the classic grid-Snake convention
(Nokia / arcade Snake) and is marked **estimated**; nothing here was read
from an original program.

The matching machine-readable sheet is in `mechanics.json` next to this file.

## Board & screen

| Value | Setting | Source |
|---|---|---|
| Grid | 20 × 20 cells | estimated (classic square Snake board) |
| Cell size | 30 px | estimated |
| Playfield | 600 × 600 px, origin (30, 100) | derived: 20 × 30 px; estimated |
| Window | 660 × 760 px, fixed size | derived from board + 30 px side margins + 100 px HUD + 60 px footer; estimated |
| HUD band | 100 px tall at the top | estimated |
| Footer | 60 px band under the board (control hints) | estimated |
| Grid lines | one per cell, brighter every 5th line | cosmetic, estimated |

## Movement & speed

| Value | Setting | Source |
|---|---|---|
| Start snake | 3 cells long, horizontal | estimated |
| Start head | cell (10, 10), centre of the board | derived: grid/2; estimated |
| Start direction | right | estimated (classic Snake starts moving right) |
| Movement | grid-stepped: the whole snake advances one cell per tick | estimated |
| Base tick | 0.140 s per cell (≈ 7.1 cells/s) | estimated |
| Speed-up | −0.0035 s per apple eaten | estimated |
| Fastest tick | 0.065 s per cell (≈ 15.4 cells/s, about 2.15× base) | estimated |
| Tick timer | accumulates frame time; a frame never runs more than one step per loop pass, but elapsed backlog is caught up | derived from requirement "plays like the original" |
| Frame delta clamp (play mode) | 0.05 s maximum per rendered frame | implementation safety |
| Turn handling | key presses are queued at most 2 deep and applied one per tick, so quick double-turns are not lost | estimated (arcade feel) |
| Reversal | pressing the opposite direction is ignored | estimated (classic rule) |
| Same-direction press | ignored | derived |

## Apples, growth & scoring

| Value | Setting | Source |
|---|---|---|
| Apples on board | 1 at a time | estimated |
| Apple spawn | uniform random empty cell (never on the snake) | estimated |
| Points per apple | 10 | estimated (arcade scoring) |
| Growth | +1 cell per apple | estimated (classic rule) |
| Speed level shown | `SPEED {base / current tick:.1}x` | derived |
| Best score | kept for the current session, updates live while playing | estimated (original arcade high score kept while powered on) |
| Eat feedback | green flash 0.12 s + 14 particle sparks | cosmetic, estimated |

## Death, win & game flow

| Value | Setting | Source |
|---|---|---|
| Wall collision | game over ("YOU HIT THE WALL") | estimated (classic walled board; no wrap-around) |
| Wrap-around | off | estimated |
| Self collision | game over ("YOU BIT YOURSELF") | estimated |
| Tail-cell rule | moving into the cell the tail is vacating this tick is allowed | estimated (standard Snake fairness rule) |
| Win condition | snake fills all 400 cells → "YOU WIN" | estimated (completeness; original is effectively unending) |
| Death feedback | red flash 0.35 s + 22 particles | cosmetic, estimated |
| Restart | resets snake, score, speed and apple; Best is kept | estimated |
| Pause | freezes simulation; resumes from the same tick timer | estimated |

## Controls

| Action | Keys | Source |
|---|---|---|
| Steer | Arrow keys or W A S D | estimated (classic + modern keyboard convention) |
| Start | Enter, Space, or any arrow key (an arrow also steers on the first tick) | estimated |
| Pause / resume | P or Escape | estimated |
| Restart | R (works while playing, paused, or on the game-over / win screen) | estimated |
| Play again after game over / win | Enter, Space or R | estimated |
| Quit | close the window | standard desktop convention |

## On-screen information

| Element | Where | Source |
|---|---|---|
| `SCORE` + value | top-left, 40 px digits | estimated; primary stat like the original |
| `BEST` + value | top-right, 40 px accent digits | estimated |
| `LENGTH n` | top-centre line 1 | estimated (helpful, keeps growth visible) |
| `SPEED x.x×` | top-centre line 2 | estimated |
| Apple | red round apple with stem/leaf, gentle pulse | procedural placeholder |
| Snake | green gradient tube, rounded segments, dark outline, eyes facing travel direction, flicking tongue | procedural placeholder |
| Title screen | dimmed board, `SNAKE`, tagline, blinking start prompt, rules reminder | estimated |
| Pause screen | dimmed board, panel with `PAUSED`, score/length, resume prompt | estimated |
| Game-over screen | dimmed board, panel with `GAME OVER`, reason, `SCORE`, `BEST`, play-again prompt | estimated |
| Win screen | same panel style with `YOU WIN`, `THE BOARD IS FULL` | estimated |
| Control hints | footer line: `ARROWS / WASD MOVE   P PAUSE   R RESTART` | estimated |

## Tool modes (not part of play)

- `--screenshot <file.png>`: starts a game, plays a short scripted S-curve
  with one apple placed on the opening path (so the frame shows score/length
  growth), draws 120 frames at 1/60 s, saves the framebuffer as PNG and exits.
  On Windows the window is made non-activating and moved to the bottom of the
  z-order after creation, and focus is handed back to the window that had it.
- `--self-test <file.json>`: starts a game like a player, then measures from
  the game state:
  1. `move` — steers right, down, left and counts cells moved (9 cells).
  2. `act` — places an apple two cells ahead, checks score +10, length +1,
     tick time reduced, and a new apple spawned off the snake.
  3. `hud` — draws a frame and checks the HUD text was emitted and that the
     top 100 px band of the rendered frame contains bright HUD pixels.

## Open unknowns

- No original target exists, so exact grid size, starting speed, speed-up
  curve, and points per apple are **estimates**, not measured values.
- Whether a "real" original wraps at walls or dies is assumed to die
  (classic Nokia/arcade behaviour).
- Persistent high scores across launches are not implemented; Best is
  per-session.
