//! `--gallery`: one PNG per screen, drawn with a fixed time step so the output is repeatable.

use macroquad::prelude::*;
use snake_core::{Cell, Dir, Rules, World};
use std::path::Path;

use crate::app::{App, Screen};
use crate::input::Actions;
use crate::view;

pub const FIXED_DT: f32 = 1.0 / 60.0;

/// The base position: three apples eaten, 30 points, record 70.
fn base(screen: Screen) -> App {
    let snake = [
        Cell::new(10, 10),
        Cell::new(9, 10),
        Cell::new(8, 10),
        Cell::new(8, 11),
        Cell::new(8, 12),
        Cell::new(9, 12),
    ];
    let world = World::with_state(
        Rules::default(),
        42,
        &snake,
        Dir::Right,
        Cell::new(15, 5),
        3,
    );
    App::scene(world, screen, 70)
}

fn scene(name: &str) -> App {
    match name {
        "title" => App::new(42, 0),
        "paused" => base(Screen::Paused),
        "gameover" => {
            // One step into the wall, with the base score.
            let snake = [Cell::new(19, 10), Cell::new(18, 10), Cell::new(17, 10)];
            let world = World::with_state(
                Rules::default(),
                42,
                &snake,
                Dir::Right,
                Cell::new(15, 5),
                3,
            );
            let mut app = App::scene(world, Screen::Playing, 70);
            app.step();
            app
        }
        "won" => base(Screen::Won),
        _ => base(Screen::Playing),
    }
}

fn ensure_parent(path: &str) {
    if let Some(dir) = Path::new(path).parent() {
        if !dir.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(dir);
        }
    }
}

fn save_png(img: &Image, path: &str) {
    ensure_parent(path);
    // Translucent fills leave alpha below 255 in the buffer; a PNG must be opaque.
    let mut opaque = img.clone();
    for alpha in (3..opaque.bytes.len()).step_by(4) {
        opaque.bytes[alpha] = 255;
    }
    opaque.export_png(path);
}

/// Writes one PNG per screen.
pub async fn run(dir: &str) {
    for name in ["title", "playing", "paused", "gameover", "won"] {
        let mut app = scene(name);
        let frames = if name == "playing" { 3 } else { 60 };
        for i in 0..frames {
            app.update(FIXED_DT, &Actions::default());
            view::draw(&app);
            if i + 1 == frames {
                let img = get_screen_data();
                save_png(&img, &format!("{dir}/{name}.png"));
            }
            next_frame().await;
        }
        println!("snake: saved {dir}/{name}.png");
    }
    std::process::exit(0);
}
