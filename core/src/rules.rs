//! Numbers that define the game. `Rules::default()` is the classic game.

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rules {
    pub width: i32,
    pub height: i32,
    pub start_len: usize,
    pub max_queued: usize,
    pub points_per_food: u32,
    /// Seconds per cell at the start.
    pub base_interval: f32,
    /// Fastest seconds per cell.
    pub min_interval: f32,
    /// Each apple multiplies the time above `min_interval` by this factor.
    pub interval_decay: f32,
}

impl Default for Rules {
    fn default() -> Self {
        Rules {
            width: 20,
            height: 20,
            start_len: 3,
            max_queued: 2,
            points_per_food: 10,
            base_interval: 0.140,
            min_interval: 0.065,
            interval_decay: 0.985,
        }
    }
}

impl Rules {
    /// Seconds per cell after `eaten` apples. Starts at `base_interval` and
    /// approaches `min_interval` without reaching it.
    pub fn interval(&self, eaten: u32) -> f32 {
        self.min_interval
            + (self.base_interval - self.min_interval) * self.interval_decay.powf(eaten as f32)
    }
}
