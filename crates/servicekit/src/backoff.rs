use std::time::{Duration, Instant};

/// When a client starts the service again: at once, then after a wait that
/// doubles up to `max` while it keeps not answering.
#[derive(Debug)]
pub struct Backoff {
    first: Duration,
    max: Duration,
    wait: Duration,
    last: Option<Instant>,
}

impl Backoff {
    pub fn new(first: Duration, max: Duration) -> Self {
        Self {
            first,
            max,
            wait: first,
            last: None,
        }
    }

    /// Whether to start one now; counts as started when it says so.
    pub fn due(&mut self) -> bool {
        if self.last.is_some_and(|t| t.elapsed() < self.wait) {
            return false;
        }
        if self.last.is_some() {
            self.wait = (self.wait * 2).min(self.max);
        }
        self.last = Some(Instant::now());
        true
    }

    /// One was started less than `d` ago.
    pub fn started_within(&self, d: Duration) -> bool {
        self.last.is_some_and(|t| t.elapsed() < d)
    }

    /// The service answered for a while (or is to start again at once).
    pub fn reset(&mut self) {
        self.wait = self.first;
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_at_once_then_waits_doubling_to_max() {
        let mut b = Backoff::new(Duration::ZERO, Duration::from_secs(60));
        assert!(b.due());
        assert!(b.started_within(Duration::from_secs(5)));
        assert!(b.due(), "a zero wait is over at once");
        let mut b = Backoff::new(Duration::from_secs(1), Duration::from_secs(60));
        assert!(b.due());
        assert!(!b.due(), "within the wait");
        b.reset();
        assert!(!b.started_within(Duration::from_secs(5)));
        assert!(b.due());
    }
}
