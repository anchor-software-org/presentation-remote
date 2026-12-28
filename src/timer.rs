use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Timer {
    before: Duration,
    since: Option<Instant>,
}

impl Timer {
    pub fn running(&self) -> bool {
        self.since.is_some()
    }

    pub fn elapsed(&self, now: Instant) -> Duration {
        self.before + self.since.map_or(Duration::ZERO, |since| now - since)
    }

    pub fn start(&mut self, now: Instant) {
        self.since.get_or_insert(now);
    }

    pub fn pause(&mut self, now: Instant) {
        self.before = self.elapsed(now);
        self.since = None;
    }

    /// Back to zero. A running timer keeps running.
    pub fn reset(&mut self, now: Instant) {
        self.before = Duration::ZERO;
        self.since = self.since.map(|_| now);
    }

    /// How long until the shown time changes, or None while paused.
    pub fn until_next_second(&self, now: Instant) -> Option<Duration> {
        let part = Duration::from_nanos(self.elapsed(now).subsec_nanos().into());
        self.running().then(|| Duration::from_secs(1) - part)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pausing_keeps_the_time_and_resetting_clears_it() {
        let start = Instant::now();
        let at = |seconds| start + Duration::from_secs(seconds);
        let mut timer = Timer::default();
        assert_eq!(timer.until_next_second(at(0)), None);

        timer.start(at(0));
        timer.start(at(5)); // already running
        timer.pause(at(10));
        assert_eq!(timer.elapsed(at(60)), Duration::from_secs(10));

        timer.start(at(60));
        assert_eq!(timer.elapsed(at(65)), Duration::from_secs(15));
        let next = at(65) + Duration::from_millis(300);
        assert_eq!(timer.until_next_second(next), Some(Duration::from_millis(700)));

        timer.reset(at(70));
        assert!(timer.running());
        assert_eq!(timer.elapsed(at(72)), Duration::from_secs(2));
    }
}
