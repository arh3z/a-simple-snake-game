//! Rules of the snake game. This crate knows nothing about drawing, colours,
//! pixels, time or the window.

mod grid;
mod rng;
mod rules;
mod world;

pub use grid::{Cell, Dir};
pub use rng::Rng;
pub use rules::Rules;
pub use world::{Death, Event, Status, World};
