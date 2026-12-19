//! Rule tests. Moved from the game crate in phase 1 (tasks 0.3 and 0.4).
//! The snake is always written head first.

use snake_core::{Cell, Death, Dir, Event, Rules, Status, World};

fn cells(list: &[(i32, i32)]) -> Vec<Cell> {
    list.iter().map(|&(x, y)| Cell::new(x, y)).collect()
}

fn run(snake: &[(i32, i32)], dir: Dir, food: (i32, i32)) -> World {
    World::with_state(
        Rules::default(),
        42,
        &cells(snake),
        dir,
        Cell::new(food.0, food.1),
        0,
    )
}

fn head(w: &World) -> (i32, i32) {
    let c = w.snake()[0];
    (c.x, c.y)
}

#[test]
fn wall_kills_and_head_stays_inside() {
    let mut w = run(&[(19, 10), (18, 10), (17, 10)], Dir::Right, (0, 0));
    let events = w.step();
    assert_eq!(w.status(), Status::Dead(Death::Wall));
    assert_eq!(
        events,
        vec![Event::Died {
            at: Cell::new(19, 10),
            cause: Death::Wall
        }]
    );
    assert_eq!(head(&w), (19, 10));
}

#[test]
fn biting_own_body_kills() {
    let mut w = run(&[(5, 5), (5, 6), (6, 6), (6, 5), (7, 5)], Dir::Up, (0, 0));
    w.steer(Dir::Right);
    w.step();
    assert_eq!(w.status(), Status::Dead(Death::SelfBite));
}

#[test]
fn tail_moves_away_so_turning_into_it_is_safe() {
    let mut w = run(&[(5, 5), (5, 6), (6, 6), (6, 5)], Dir::Up, (0, 0));
    w.steer(Dir::Right);
    w.step();
    assert_eq!(w.status(), Status::Running);
    assert_eq!(head(&w), (6, 5));
    assert_eq!(w.vacated(), Some(Cell::new(6, 5)));
}

#[test]
fn reverse_turn_is_ignored() {
    let mut w = run(&[(10, 10), (9, 10), (8, 10)], Dir::Right, (0, 0));
    w.steer(Dir::Left);
    w.step();
    assert_eq!(head(&w), (11, 10));
}

#[test]
fn third_queued_turn_is_dropped() {
    let mut w = run(&[(10, 10), (9, 10), (8, 10)], Dir::Right, (0, 0));
    w.steer(Dir::Left); // reverse: ignored
    w.step(); // head at (11, 10)
    w.steer(Dir::Up);
    w.steer(Dir::Left);
    w.steer(Dir::Down); // queue is full: dropped
    w.step();
    w.step();
    w.step();
    assert_eq!(w.status(), Status::Running);
    assert_eq!(head(&w), (9, 9));
}

#[test]
fn eating_grows_scores_and_spawns_food() {
    let mut w = run(&[(10, 10), (9, 10), (8, 10)], Dir::Right, (11, 10));
    let events = w.step();
    assert_eq!(
        events,
        vec![Event::Ate {
            at: Cell::new(11, 10)
        }]
    );
    assert_eq!(w.snake().len(), 4);
    assert_eq!(w.score(), 10);
    assert_eq!(w.eaten(), 1);
    let food = w.food().expect("food after eating");
    assert!(!w.snake().contains(&food));
    assert_eq!(w.vacated(), None);
}

#[test]
fn speed_curve_matches_spec() {
    let rules = Rules::default();
    // Rounded to 4 decimals in SPEC.md, hence the tolerance.
    let cases: [(u32, f32); 6] = [
        (0, 0.1400),
        (22, 0.1188),
        (50, 0.1002),
        (100, 0.0815),
        (200, 0.0687),
        (397, 0.0652),
    ];
    for (apples, seconds) in cases {
        assert!(
            (rules.interval(apples) - seconds).abs() < 1e-4,
            "{apples} apples: {} != {seconds}",
            rules.interval(apples)
        );
    }
}

#[test]
fn step_interval_follows_eaten_apples() {
    let mut w = run(&[(10, 10), (9, 10), (8, 10)], Dir::Right, (11, 10));
    assert!((w.step_interval() - 0.140).abs() < 1e-6);
    w.step();
    assert!((w.step_interval() - 0.138_875).abs() < 1e-5);
}
