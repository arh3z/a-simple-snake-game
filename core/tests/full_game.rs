//! A whole run with an automatic pilot that loops over all 400 cells.

use snake_core::{Cell, Dir, Rules, Status, World};

/// The pilot's next step for a head at `c`. A loop through every cell.
fn lap(c: (i32, i32)) -> (i32, i32) {
    let (w, h) = (20, 20);
    match c {
        (0, 0) => (1, 0),
        (0, _) => (0, -1),
        (x, y) if y % 2 == 0 => {
            if x < w - 1 {
                (1, 0)
            } else {
                (0, 1)
            }
        }
        (x, y) => {
            if x > 1 || y == h - 1 {
                (-1, 0)
            } else {
                (0, 1)
            }
        }
    }
}

fn dir_of(delta: (i32, i32)) -> Dir {
    match delta {
        (0, -1) => Dir::Up,
        (0, 1) => Dir::Down,
        (-1, 0) => Dir::Left,
        (1, 0) => Dir::Right,
        other => panic!("not a unit step: {other:?}"),
    }
}

#[test]
fn pilot_wins_for_known_seeds() {
    let cases = [
        (1u64, (6, 1), 40557),
        (7, (7, 1), 38658),
        (42, (16, 0), 40449),
    ];
    for (seed, first_apple, steps_to_win) in cases {
        let mut w = World::new(Rules::default(), seed);
        assert_eq!(
            w.food(),
            Some(Cell::new(first_apple.0, first_apple.1)),
            "seed {seed}: first apple"
        );
        let mut steps = 0;
        while w.status() == Status::Running {
            let head = w.snake()[0];
            w.steer(dir_of(lap((head.x, head.y))));
            w.step();
            steps += 1;
            assert!(steps < 100_000, "seed {seed}: pilot did not finish");
        }
        assert_eq!(w.status(), Status::Won, "seed {seed}: not won");
        assert_eq!(w.score(), 3970, "seed {seed}: score");
        assert_eq!(w.snake().len(), 400, "seed {seed}: length");
        assert_eq!(steps, steps_to_win, "seed {seed}: steps");
    }
}
