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
    /// Seconds removed from the interval for each apple eaten.
    pub interval_step: f32,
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
            interval_step: 0.0035,
        }
    }
}

impl Rules {
    /// Seconds per cell after `eaten` apples.
    pub fn interval(&self, eaten: u32) -> f32 {
        (self.base_interval - self.interval_step * eaten as f32).max(self.min_interval)
    }
}
