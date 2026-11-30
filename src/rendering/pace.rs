use std::{
    num::NonZeroU64,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug)]
pub enum Pace {
    Soon,
    At(Instant),
    Event,
    Stop,
}

impl Pace {
    pub const FPS60: Duration = Self::interval(NonZeroU64::new(60).unwrap());

    #[inline]
    pub const fn interval(fps: NonZeroU64) -> Duration {
        const ONE_SECOND: u64 = 1_000_000_000;
        Duration::from_nanos(ONE_SECOND / fps.get())
    }

    #[inline]
    pub fn every(interval: Duration) -> Pace {
        let origin = Instant::now();
        Self::At(origin + interval)
    }
}
