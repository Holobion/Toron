use std::{
    collections::HashMap,
    hash::Hash,
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};

/// Number of tracked keys above which expired windows are dropped.
const CLEANUP_THRESHOLD: usize = 10_000;

/// The limit is reached; the caller may retry after this delay.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RetryAfter(pub Duration);

#[derive(Clone, Copy, Debug)]
struct Window {
    started: Instant,
    count: u32,
}

/// In-memory fixed-window rate limiter: at most `limit` hits per key in each `window`.
/// State is per process, which fits the single backend instance.
#[derive(Debug)]
pub struct RateLimiter<K> {
    limit: u32,
    window: Duration,
    windows: Mutex<HashMap<K, Window>>,
}

impl<K: Eq + Hash + Clone> RateLimiter<K> {
    pub fn new(limit: u32, window: Duration) -> Self {
        Self {
            limit,
            window,
            windows: Mutex::new(HashMap::new()),
        }
    }

    /// Counts one hit for `key` at `now`.
    ///
    /// Returns [`RetryAfter`] without counting when the key has already reached the limit.
    pub fn hit(&self, key: &K, now: Instant) -> Result<(), RetryAfter> {
        self.update(key, now, true)
    }

    /// Checks that `key` is under the limit at `now` without counting a hit.
    ///
    /// Returns [`RetryAfter`] when the key has reached the limit.
    pub fn check(&self, key: &K, now: Instant) -> Result<(), RetryAfter> {
        self.update(key, now, false)
    }

    fn update(&self, key: &K, now: Instant, count: bool) -> Result<(), RetryAfter> {
        let mut windows = self.windows.lock().unwrap_or_else(PoisonError::into_inner);
        if windows.len() > CLEANUP_THRESHOLD {
            windows.retain(|_, window| now.duration_since(window.started) < self.window);
        }
        let window = windows.entry(key.clone()).or_insert(Window {
            started: now,
            count: 0,
        });
        let elapsed = now.duration_since(window.started);
        if elapsed >= self.window {
            *window = Window {
                started: now,
                count: 0,
            };
        }
        if window.count >= self.limit {
            return Err(RetryAfter(
                self.window
                    .saturating_sub(now.duration_since(window.started)),
            ));
        }
        if count {
            window.count += 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    #[test]
    fn allows_the_limit_then_refuses_until_the_window_ends() {
        let limiter = RateLimiter::new(2, MINUTE);
        let start = Instant::now();

        assert_eq!(limiter.hit(&"a", start), Ok(()));
        assert_eq!(limiter.hit(&"a", start), Ok(()));
        assert_eq!(
            limiter.hit(&"a", start + Duration::from_secs(20)),
            Err(RetryAfter(Duration::from_secs(40)))
        );
        assert_eq!(limiter.hit(&"b", start), Ok(()), "keys are independent");
        assert_eq!(limiter.hit(&"a", start + MINUTE), Ok(()), "a new window");
    }

    #[test]
    fn check_does_not_count() {
        let limiter = RateLimiter::new(1, MINUTE);
        let now = Instant::now();

        assert_eq!(limiter.check(&"a", now), Ok(()));
        assert_eq!(limiter.check(&"a", now), Ok(()));
        assert_eq!(limiter.hit(&"a", now), Ok(()));
        assert!(limiter.check(&"a", now).is_err());
    }
}
