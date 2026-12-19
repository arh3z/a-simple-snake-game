//! The app: which screen is showing, the clock, and the link between input and the world.
//! Only this file advances the world.

use snake_core::{Event, Rng, Rules, World};

use crate::fx::Fx;
use crate::input::{steers, Actions};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    Playing,
    Paused,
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
    /// Animation time. Keeps running on the title and game-over screens.
    pub time: f32,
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
            seeds: Rng::new(!0),
        }
    }

    pub fn update(&mut self, dt: f32, actions: &Actions) {
        self.time += dt;
        self.fx.update(dt);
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
            Screen::GameOver | Screen::Won => {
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

    /// Advances the world one cell and passes what happened to the effects and the screen.
    pub(crate) fn step(&mut self) {
        for event in self.world.step() {
            self.fx.on_event(event);
            match event {
                Event::Ate { .. } => {}
                Event::Died { .. } => self.screen = Screen::GameOver,
                Event::Won => self.screen = Screen::Won,
            }
        }
        self.best = self.best.max(self.world.score());
    }
}
