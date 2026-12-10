use std::time::{Duration, Instant};

mod error;
pub use error::Error;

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
            return Err(Error::new(
                self.access_interval,
                self.last_access.elapsed(),
            ));
        }

        self.last_access = Instant::now();
        Ok(&mut self.data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::sleep;

    #[test]
    fn interval_elapsed() {
        let dur = Duration::from_secs(3);

        let mut item = MinAccessInterval::new((), dur);
        sleep(dur + Duration::from_millis(100));

        assert!(item.try_get_mut().is_ok())
    }

    #[test]
    fn interval_not_elapsed() {
        let dur = Duration::from_secs(3);

        let mut item = MinAccessInterval::new((), dur);

        match item.try_get_mut() {
            Err(e) => eprintln!("{e}"),
            Ok(_) => panic!("expected an error, the interval has not elapsed"),
        }
    }
}
