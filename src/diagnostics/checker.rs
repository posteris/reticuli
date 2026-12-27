use std::time::Instant;

use crate::{
    common::{cell::Cell, color::Color, grid::Grid},
    rendering::{pace::Pace, painter::Painter},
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
    fn paint(&mut self, frame: &mut Grid) -> Pace {
        let pace = Pace::every(Pace::FPS60);
        let elapsed = self.origin.elapsed();
        let shift = (elapsed.as_nanos() / Pace::FPS60.as_nanos()) as u32;

        for (y, row) in frame.rows_mut().enumerate() {
            for (x, cell) in row.cells_mut().iter_mut().enumerate() {
                let x = x as u32 + shift;
                let y = y as u32;

                if (x / 3) % 2 == (y / 3) % 2 {
                    *cell = Cell::solid(Color::new(230, 120, 40, 255));
                } else {
                    *cell = Cell::solid(Color::new(20, 30, 50, 255));
                }
            }
        }

        pace
    }
}
