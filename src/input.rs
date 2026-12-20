//! Keys, read once per frame, and the turns they ask for.

use macroquad::prelude::*;
use snake_core::Dir;

#[derive(Default, Clone, Copy)]
pub struct Actions {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub start: bool,
    pub pause: bool,
    pub restart: bool,
    pub mute: bool,
    /// Any key except mute, which only toggles the sound.
    pub any_key: bool,
}

pub fn read_actions() -> Actions {
    Actions {
        up: is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W),
        down: is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S),
        left: is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A),
        right: is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D),
        start: is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::KpEnter)
            || is_key_pressed(KeyCode::Space),
        pause: is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape),
        restart: is_key_pressed(KeyCode::R),
        mute: is_key_pressed(KeyCode::M),
        any_key: get_keys_pressed().iter().any(|&k| k != KeyCode::M),
    }
}

/// Every arrow pressed this frame, in the order up, down, left, right.
pub fn steers(a: &Actions) -> Vec<Dir> {
    let mut dirs = Vec::new();
    if a.up {
        dirs.push(Dir::Up);
    }
    if a.down {
        dirs.push(Dir::Down);
    }
    if a.left {
        dirs.push(Dir::Left);
    }
    if a.right {
        dirs.push(Dir::Right);
    }
    dirs
}
