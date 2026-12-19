//! The state of one run and the rule that moves it forward.

use std::collections::VecDeque;

use crate::{Cell, Dir, Rng, Rules};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Death {
    Wall,
    SelfBite,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Running,
    Dead(Death),
    Won,
}

/// What happened during one `step`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    /// An apple was eaten in `at`.
    Ate {
        at: Cell,
    },
    /// The snake died. `at` is the head, which does not move on death.
    Died {
        at: Cell,
        cause: Death,
    },
    Won,
}

#[derive(Clone, Debug)]
pub struct World {
    rules: Rules,
    /// Head first.
    snake: VecDeque<Cell>,
    dir: Dir,
    queued: VecDeque<Dir>,
    food: Option<Cell>,
    eaten: u32,
    status: Status,
    vacated: Option<Cell>,
    rng: Rng,
}

impl World {
    /// A new run: snake in the middle of the board, moving right, one apple.
    pub fn new(rules: Rules, seed: u64) -> Self {
        let cx = rules.width / 2;
        let cy = rules.height / 2;
        let snake = (0..rules.start_len as i32)
            .map(|i| Cell::new(cx - i, cy))
            .collect();
        let mut world = World {
            rules,
            snake,
            dir: Dir::Right,
            queued: VecDeque::new(),
            food: None,
            eaten: 0,
            status: Status::Running,
            vacated: None,
            rng: Rng::new(seed),
        };
        world.food = world.spawn_food();
        world
    }

    /// A run with a given position. Used by tests and by the gallery.
    /// `snake` is head first.
    pub fn with_state(
        rules: Rules,
        seed: u64,
        snake: &[Cell],
        dir: Dir,
        food: Cell,
        eaten: u32,
    ) -> Self {
        World {
            rules,
            snake: snake.iter().copied().collect(),
            dir,
            queued: VecDeque::new(),
            food: Some(food),
            eaten,
            status: Status::Running,
            vacated: None,
            rng: Rng::new(seed),
        }
    }

    /// Queues a turn. Reversing and repeating the last direction are ignored,
    /// and at most `max_queued` turns wait at once.
    pub fn steer(&mut self, dir: Dir) {
        if self.status != Status::Running {
            return;
        }
        let last = self.queued.back().copied().unwrap_or(self.dir);
        if dir == last || dir == last.opposite() {
            return;
        }
        if self.queued.len() < self.rules.max_queued {
            self.queued.push_back(dir);
        }
    }

    /// Advances one cell. Returns what happened, in order.
    pub fn step(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        if self.status != Status::Running {
            return events;
        }
        self.vacated = None;
        if let Some(d) = self.queued.pop_front() {
            self.dir = d;
        }
        let head = self.snake[0];
        let (dx, dy) = self.dir.delta();
        let next = Cell::new(head.x + dx, head.y + dy);

        if !self.in_bounds(next) {
            return self.die(head, Death::Wall, events);
        }

        let growing = self.food == Some(next);
        let len = self.snake.len();
        for (i, cell) in self.snake.iter().enumerate() {
            // The tail empties out this step, unless the snake is growing.
            if i == len - 1 && !growing {
                continue;
            }
            if *cell == next {
                return self.die(head, Death::SelfBite, events);
            }
        }

        self.snake.push_front(next);
        if growing {
            self.eaten += 1;
            events.push(Event::Ate { at: next });
            match self.spawn_food() {
                Some(cell) => self.food = Some(cell),
                None => {
                    self.food = None;
                    self.status = Status::Won;
                    events.push(Event::Won);
                }
            }
        } else {
            self.vacated = self.snake.pop_back();
        }
        events
    }

    pub fn rules(&self) -> &Rules {
        &self.rules
    }

    pub fn snake(&self) -> &VecDeque<Cell> {
        &self.snake
    }

    pub fn dir(&self) -> Dir {
        self.dir
    }

    pub fn food(&self) -> Option<Cell> {
        self.food
    }

    pub fn eaten(&self) -> u32 {
        self.eaten
    }

    pub fn score(&self) -> u32 {
        self.eaten * self.rules.points_per_food
    }

    pub fn status(&self) -> Status {
        self.status
    }

    /// The cell the tail left in the last step, if it did not grow.
    pub fn vacated(&self) -> Option<Cell> {
        self.vacated
    }

    /// Seconds per cell right now.
    pub fn step_interval(&self) -> f32 {
        self.rules.interval(self.eaten)
    }

    fn die(&mut self, head: Cell, cause: Death, mut events: Vec<Event>) -> Vec<Event> {
        self.status = Status::Dead(cause);
        events.push(Event::Died { at: head, cause });
        events
    }

    fn in_bounds(&self, c: Cell) -> bool {
        c.x >= 0 && c.y >= 0 && c.x < self.rules.width && c.y < self.rules.height
    }

    /// A random empty cell, or `None` if the board is full.
    fn spawn_food(&mut self) -> Option<Cell> {
        let mut free = Vec::new();
        for y in 0..self.rules.height {
            for x in 0..self.rules.width {
                let c = Cell::new(x, y);
                if !self.snake.contains(&c) {
                    free.push(c);
                }
            }
        }
        if free.is_empty() {
            return None;
        }
        let idx = self.rng.next_u32() as usize % free.len();
        Some(free[idx])
    }
}
