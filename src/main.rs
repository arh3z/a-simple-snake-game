#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Snake: a classic grid game built with macroquad.
//!
//! Usage:
//!   cargo run                              play the game
//!   cargo run -- --gallery shots/new       write one PNG per screen and exit
//!   cargo test                             run the tests

mod app;
mod audio;
mod fx;
mod gallery;
mod icon;
mod icon_art;
mod input;
mod record;
mod view;

use macroquad::prelude::*;

use app::App;
use audio::Sounds;
use input::read_actions;
use view::theme::{WIN_H, WIN_W};

enum Mode {
    Play,
    Gallery(String),
}

fn parse_mode() -> Mode {
    let argv: Vec<String> = std::env::args().collect();
    let mut mode = Mode::Play;
    let mut i = 1;
    while i < argv.len() {
        if argv[i] == "--gallery" && i + 1 < argv.len() {
            mode = Mode::Gallery(argv[i + 1].clone());
            i += 1;
        }
        i += 1;
    }
    mode
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Snake".to_owned(),
        window_width: WIN_W,
        window_height: WIN_H,
        window_resizable: false,
        high_dpi: false,
        sample_count: 0,
        icon: Some(icon::icon()),
        ..Default::default()
    }
}

async fn play() {
    let seed = (macroquad::miniquad::date::now() * 1000.0) as u64;
    let mut app = App::new(seed, record::load());
    let mut sounds = Sounds::load().await;
    loop {
        let dt = get_frame_time().min(0.05);
        let actions = read_actions();
        if actions.mute {
            sounds.muted = !sounds.muted;
        }
        let best = app.best;
        app.update(dt, &actions);
        if app.best != best {
            record::save(app.best);
        }
        for &event in &app.events {
            sounds.play(event);
        }
        view::draw(&app);
        next_frame().await;
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    match parse_mode() {
        Mode::Play => play().await,
        Mode::Gallery(dir) => gallery::run(&dir).await,
    }
}
