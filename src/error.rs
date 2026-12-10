use std::{fmt::Display, time::Duration};

/// A single-variant error type.
#[derive(Debug)]
pub struct Error {
    interval: Duration,
    elapsed: Duration,
}

impl Error {
    pub fn new(interval: Duration, elapsed: Duration) -> Self {
        Self { interval, elapsed }
    }
}

impl std::error::Error for Error {}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the access interval has not elapsed yet (interval: {:.2}s, elapsed: {:.2}s)",
            self.interval.as_secs_f32(),
            self.elapsed.as_secs_f32()
        )
    }
}
