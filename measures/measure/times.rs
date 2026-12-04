// SPDX-License-Identifier: MIT OR Apache-2.0
//! Sums up many measured times: the one in the middle (the median), and the one that 1% of them
//! are slower than.

use std::time::Duration;

use crate::Failure;

/// Many measured times of the same thing.
pub(crate) struct Times {
    sorted: Vec<Duration>,
}

impl Times {
    /// Does `work` `count` times, and keeps how long each one took.
    pub(crate) fn of(
        count: usize,
        mut work: impl FnMut() -> Result<Duration, Failure>,
    ) -> Result<Self, Failure> {
        let mut sorted = Vec::new();
        for _ in 0..count {
            sorted.push(work()?);
        }
        sorted.sort_unstable();
        Ok(Self { sorted })
    }

    /// The median, in microseconds.
    pub(crate) fn median(&self) -> String {
        self.after_percent(50)
    }

    /// The time that 1% of the times are slower than, in microseconds.
    pub(crate) fn slowest_hundredth(&self) -> String {
        self.after_percent(99)
    }

    /// The time, in microseconds, that `percent`% of the times are no longer than.
    fn after_percent(&self, percent: usize) -> String {
        let place = self.sorted.len().saturating_mul(percent) / 100;
        let time = self.sorted.get(place).copied().unwrap_or_default();
        format!("{:.1}", time.as_secs_f64() * 1_000_000.0)
    }
}
