use std::{
    fmt::Display,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy)]
pub struct MinAccessInterval<T> {
    access_interval: Duration,
    last_access: Instant,
    data: T,
}

impl<T> MinAccessInterval<T> {
    pub fn new(data: T, access_interval: Duration) -> Self {
        Self {
            access_interval,
            last_access: Instant::now(),
            data,
        }
    }

    pub fn get(&self) -> &T {
        &self.data
    }

    pub fn try_get_mut(&mut self) -> Result<&mut T, Error> {
        if self.last_access.elapsed() < self.access_interval {
            return Err(Error::new(self.access_interval, self.last_access.elapsed()));
        }

        self.last_access = Instant::now();
        Ok(&mut self.data)
    }
}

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
            "the access interval has not yet elapsed; interval: {:.2}, elapsed: {:.2}",
            self.interval.as_secs_f32(),
            self.elapsed.as_secs_f32()
        )
    }
}
