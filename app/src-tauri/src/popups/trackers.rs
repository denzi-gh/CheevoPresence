use std::collections::BTreeSet;
use std::time::Duration;

const SAME_START: Duration = Duration::from_millis(250);

#[derive(Default)]
pub struct Trackers {
    trackers: Vec<Tracker>,
    started: u32,
}

struct Tracker {
    id: u32,
    attempts: BTreeSet<u32>,
    elapsed: Duration,
}

impl Trackers {
    pub fn start(&mut self, leaderboard: u32) -> Option<u32> {
        let together = self
            .trackers
            .iter_mut()
            .find(|tracker| !tracker.attempts.is_empty() && tracker.elapsed < SAME_START);
        if let Some(tracker) = together {
            tracker.attempts.insert(leaderboard);
            return None;
        }
        self.started += 1;
        self.trackers.push(Tracker {
            id: self.started,
            attempts: BTreeSet::from([leaderboard]),
            elapsed: Duration::ZERO,
        });
        Some(self.started)
    }

    pub fn stop(&mut self, leaderboard: u32) -> Option<u32> {
        let tracker = self
            .trackers
            .iter_mut()
            .find(|tracker| tracker.attempts.contains(&leaderboard))?;
        tracker.attempts.remove(&leaderboard);
        tracker.attempts.is_empty().then_some(tracker.id)
    }

    pub fn remove(&mut self, id: u32) {
        self.trackers.retain(|tracker| tracker.id != id);
    }

    pub fn clear(&mut self) -> Vec<u32> {
        self.trackers.drain(..).map(|tracker| tracker.id).collect()
    }

    pub fn advance(&mut self, passed: Duration) -> Vec<(u32, String)> {
        self.trackers
            .iter_mut()
            .filter(|tracker| !tracker.attempts.is_empty())
            .map(|tracker| {
                tracker.elapsed += passed;
                (tracker.id, display(tracker.elapsed))
            })
            .collect()
    }
}

pub fn display(time: Duration) -> String {
    let seconds = time.as_secs();
    let tenths = time.subsec_millis() / 100;
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours == 0 {
        format!("{minutes}:{seconds:02}.{tenths}")
    } else {
        format!("{hours}h{minutes:02}:{seconds:02}.{tenths}")
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{Trackers, display};

    const SECOND: Duration = Duration::from_secs(1);

    #[test]
    fn a_time_reads_like_one_from_retroachievements() {
        assert_eq!(display(Duration::ZERO), "0:00.0");
        assert_eq!(display(Duration::from_millis(83_459)), "1:23.4");
        assert_eq!(display(Duration::from_millis(3_723_459)), "1h02:03.4");
    }

    #[test]
    fn attempts_that_start_together_share_a_tracker_until_the_last_one_ends() {
        let mut trackers = Trackers::default();
        assert_eq!(trackers.start(10), Some(1));
        assert_eq!(trackers.start(11), None);
        assert_eq!(trackers.advance(SECOND), [(1, "0:01.0".to_owned())]);
        assert_eq!(trackers.start(12), Some(2));
        assert_eq!(trackers.stop(10), None);
        assert_eq!(trackers.stop(11), Some(1));
        assert_eq!(trackers.stop(11), None);
    }

    #[test]
    fn a_stopped_tracker_keeps_its_time_until_it_is_removed() {
        let mut trackers = Trackers::default();
        trackers.start(10);
        trackers.stop(10);
        assert_eq!(trackers.start(10), Some(2));
        assert_eq!(trackers.advance(SECOND), [(2, "0:01.0".to_owned())]);
        assert_eq!(trackers.clear(), [1, 2]);
        trackers.start(10);
        trackers.remove(3);
        assert!(trackers.clear().is_empty());
    }
}
