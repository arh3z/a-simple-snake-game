//! The app: which screen is showing, the clock, and the link between input and the world.
//! Only this file advances the world.

use snake_core::{Event, Rng, Rules, Status, World};

use crate::fx::Fx;
use crate::input::{steers, Actions};

/// How long the crash or the win stays on screen before its panel.
const ENDING_TIME: f32 = 0.6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Title,
    Playing,
    Paused,
    /// The moment after a crash or a win. Effects run, the board is frozen.
    Ending {
        left: f32,
    },
    GameOver,
    Won,
}

pub struct App {
    pub world: World,
    pub screen: Screen,
    pub best: u32,
    pub fx: Fx,
    /// Seconds since the last step while playing.
    pub clock: f32,
    /// Animation time. Keeps running in every screen, pause included.
    pub time: f32,
    /// Time for things in the world (tongue, apple pulse). Stops while paused.
    pub world_time: f32,
    /// What the world did in the last `update`, for the sound.
    pub events: Vec<Event>,
    /// Seeds for the runs that follow the first one.
    seeds: Rng,
}

impl App {
    /// The app as the player first sees it: title screen, board from `seed`.
    pub fn new(seed: u64, best: u32) -> Self {
        App {
            world: World::new(Rules::default(), seed),
            screen: Screen::Title,
            best,
            fx: Fx::new(seed),
            clock: 0.0,
            time: 0.0,
            world_time: 0.0,
            events: Vec::new(),
            seeds: Rng::new(!seed),
        }
    }

    /// An app showing a given position. Used by the gallery and the tests.
    pub fn scene(world: World, screen: Screen, best: u32) -> Self {
        App {
            world,
            screen,
            best,
            fx: Fx::new(0),
            clock: 0.0,
            time: 0.0,
            world_time: 0.0,
            events: Vec::new(),
            seeds: Rng::new(!0),
        }
    }

    /// How far the snake has moved toward its next cell, from 0 to 1.
    pub fn alpha(&self) -> f32 {
        match self.screen {
            Screen::Playing | Screen::Paused => {
                (self.clock / self.world.step_interval()).clamp(0.0, 1.0)
            }
            _ => 1.0,
        }
    }

    pub fn update(&mut self, dt: f32, actions: &Actions) {
        self.events.clear();
        self.time += dt;
        if self.screen != Screen::Paused {
            self.world_time += dt;
            self.fx.update(dt);
        }
        match self.screen {
            Screen::Title => {
                if actions.start || !steers(actions).is_empty() {
                    self.start_run();
                    for d in steers(actions) {
                        self.world.steer(d);
                    }
                }
            }
            Screen::Playing => {
                if actions.pause {
                    self.screen = Screen::Paused;
                    return;
                }
                if actions.restart {
                    self.start_run();
                    return;
                }
                for d in steers(actions) {
                    self.world.steer(d);
                }
                self.clock += dt;
                while self.clock >= self.world.step_interval() && self.screen == Screen::Playing {
                    self.clock -= self.world.step_interval();
                    self.step();
                }
            }
            Screen::Paused => {
                if actions.pause {
                    self.screen = Screen::Playing;
                } else if actions.restart {
                    self.start_run();
                }
            }
            Screen::Ending { left } => {
                if actions.restart {
                    self.start_run();
                } else {
                    let left = left - dt;
                    self.screen = if left > 0.0 {
                        Screen::Ending { left }
                    } else {
                        self.final_screen()
                    };
                }
            }
            Screen::GameOver => {
                if actions.any_key || actions.start || actions.restart {
                    self.start_run();
                }
            }
            Screen::Won => {
                if actions.start || actions.restart {
                    self.start_run();
                }
            }
        }
    }

    fn start_run(&mut self) {
        let seed = self.seeds.next_u32() as u64;
        self.world = World::new(Rules::default(), seed);
        self.clock = 0.0;
        self.fx.reset();
        self.screen = Screen::Playing;
    }

    fn final_screen(&self) -> Screen {
        match self.world.status() {
            Status::Won => Screen::Won,
            _ => Screen::GameOver,
        }
    }

    /// Advances the world one cell and passes what happened to the effects and the screen.
    pub(crate) fn step(&mut self) {
        for event in self.world.step() {
            self.fx.on_event(event);
            self.events.push(event);
            match event {
                Event::Ate { .. } => {}
                Event::Died { .. } | Event::Won => {
                    self.screen = Screen::Ending { left: ENDING_TIME };
                }
            }
        }
        self.best = self.best.max(self.world.score());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::*;
    use snake_core::{Cell, Dir, Rules, World};

    #[test]
    fn pause_freezes_particles() {
        let world = World::new(Rules::default(), 1);
        let mut app = App::scene(world, Screen::Playing, 0);
        app.fx.particles.push(crate::fx::Particle {
            pos: vec2(50.0, 50.0),
            vel: vec2(100.0, 0.0),
            life: 0.45,
            max_life: 0.45,
            radius: 2.0,
            color: WHITE,
        });
        app.screen = Screen::Paused;
        let before = app.fx.particles[0].pos;
        for _ in 0..30 {
            app.update(1.0 / 60.0, &Actions::default());
        }
        assert_eq!(app.fx.particles[0].pos, before);
        assert_eq!(app.world_time, 0.0);
    }

    /// A position one step before the wall: the next step is a crash.
    fn about_to_crash() -> App {
        let snake = [Cell::new(19, 10), Cell::new(18, 10), Cell::new(17, 10)];
        let world = World::with_state(Rules::default(), 42, &snake, Dir::Right, Cell::new(0, 0), 0);
        let mut app = App::scene(world, Screen::Playing, 0);
        app.clock = app.world.step_interval();
        app
    }

    #[test]
    fn crash_shows_the_board_for_a_moment_then_the_panel() {
        let mut app = about_to_crash();
        app.update(0.0, &Actions::default());
        assert!(matches!(app.screen, Screen::Ending { .. }));
        app.update(0.4, &Actions::default());
        assert!(matches!(app.screen, Screen::Ending { .. }));
        app.update(0.4, &Actions::default());
        assert_eq!(app.screen, Screen::GameOver);
    }

    #[test]
    fn enter_does_nothing_during_the_ending_but_r_restarts() {
        let mut app = about_to_crash();
        app.update(0.0, &Actions::default());
        app.update(
            0.1,
            &Actions {
                start: true,
                ..Default::default()
            },
        );
        assert!(matches!(app.screen, Screen::Ending { .. }));
        app.update(
            0.1,
            &Actions {
                restart: true,
                ..Default::default()
            },
        );
        assert_eq!(app.screen, Screen::Playing);
    }

    #[test]
    fn alpha_is_zero_right_after_a_step_and_one_on_other_screens() {
        let mut app = about_to_crash();
        app.clock = 0.0;
        assert_eq!(app.alpha(), 0.0);
        app.screen = Screen::Title;
        assert_eq!(app.alpha(), 1.0);
    }

    #[test]
    fn any_key_restarts_after_dying_but_not_during_the_ending() {
        let any_key = Actions {
            any_key: true,
            ..Default::default()
        };
        let mut app = about_to_crash();
        app.update(0.0, &Actions::default());
        app.update(0.1, &any_key);
        assert!(matches!(app.screen, Screen::Ending { .. }));
        app.update(1.0, &Actions::default());
        assert_eq!(app.screen, Screen::GameOver);
        app.update(0.1, &any_key);
        assert_eq!(app.screen, Screen::Playing);
    }

    #[test]
    fn a_win_needs_enter_or_r() {
        let world = World::new(Rules::default(), 1);
        let mut app = App::scene(world, Screen::Won, 0);
        app.update(
            0.1,
            &Actions {
                any_key: true,
                ..Default::default()
            },
        );
        assert_eq!(app.screen, Screen::Won);
    }
}
