use std::{
    thread,
    time::{Duration, Instant},
};

use crate::core::settings::ClockSettings;

/// Defines an engine clock that used
/// for proper engine ticks
pub struct Clock {
    /// One tick duration
    tick_duration: Duration,

    /// Tick start time
    tick_start_time: Instant,
}

/// Clock implementation
impl Clock {
    /// Creates a new clock with specified settings
    pub fn new(settings: ClockSettings) -> Self {
        Self {
            tick_duration: Duration::from_secs_f64(1.0 / settings.ticks_per_second as f64),
            tick_start_time: Instant::now(),
        }
    }

    /// Begins clock tick
    pub fn begin(&mut self) {
        self.tick_start_time = Instant::now()
    }

    /// Ends clock tick
    pub fn end(&mut self) {
        // Calculating elapsed time
        let elapsed = self.tick_start_time.elapsed();

        // If elapsed time is less than tick duration
        if elapsed < self.tick_duration {
            // Sleeping rest time
            thread::sleep(self.tick_duration - elapsed);
        }
    }
}
