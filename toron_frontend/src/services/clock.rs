use crate::models::Timestamp;

/// A source of the current time.
pub trait Clock {
    /// Returns the current instant.
    fn now(&mut self) -> Timestamp;
}

/// The real wall clock.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    #[cfg(target_arch = "wasm32")]
    fn now(&mut self) -> Timestamp {
        Timestamp::from_millis(js_sys::Date::now() as u64)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn now(&mut self) -> Timestamp {
        use std::time::{SystemTime, UNIX_EPOCH};
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis() as u64);
        Timestamp::from_millis(millis)
    }
}

/// A clock for tests that moves forward by one millisecond on every call.
#[cfg(test)]
#[derive(Clone, Debug)]
pub struct StepClock {
    next: u64,
}

#[cfg(test)]
impl StepClock {
    /// Builds a clock whose first reading is `start` milliseconds.
    pub fn starting_at(start: u64) -> Self {
        Self { next: start }
    }
}

#[cfg(test)]
impl Clock for StepClock {
    fn now(&mut self) -> Timestamp {
        let current = self.next;
        self.next += 1;
        Timestamp::from_millis(current)
    }
}
