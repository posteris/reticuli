use std::time::Instant;

use crate::{
    common::{cell::Cell, color::Color},
    rendering::{canvas::Canvas, pace::Pace, painter::Painter},
};

pub struct Checker {
    origin: Instant,
}

impl Checker {
    #[inline]
    pub fn new() -> Self {
        let origin = Instant::now();
        Self { origin }
    }
}

impl Default for Checker {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl Painter for Checker {
    fn paint(&mut self, canvas: &mut Canvas) -> Pace {
        let interval = Pace::interval(60);
        let pace = Pace::from(interval);
        let elapsed = self.origin.elapsed();
        let shift = (elapsed.as_millis() / interval.as_millis()) as u32;

        canvas.fill_with(|position| {
            let x = position.x() as u32 + shift;
            let y = position.y() as u32;

            if (x / 3) % 2 == (y / 3) % 2 {
                Cell::solid(Color::new(230, 120, 40, 255))
            } else {
                Cell::solid(Color::new(20, 30, 50, 255))
            }
        });

        pace
    }
}
