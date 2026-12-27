use std::time::Instant;

use crate::{
    common::{cell::Cell, color::Color, grid::Grid},
    rendering::{pace::Pace, painter::Painter},
};

pub struct Chaos {
    origin: Instant,
}

impl Chaos {
    #[inline]
    pub fn new() -> Self {
        let origin = Instant::now();
        Self { origin }
    }
}

impl Default for Chaos {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl Painter for Chaos {
    fn paint(&mut self, frame: &mut Grid) -> Pace {
        let seed = self.origin.elapsed().as_micros() as u32;

        for (y, row) in frame.rows_mut().enumerate() {
            for (x, cell) in row.cells_mut().iter_mut().enumerate() {
                let (xh, yh) = (x as u32, y as u32);
                let mut h = xh
                    .wrapping_mul(374_761_393)
                    .wrapping_add(yh.wrapping_mul(668_265_263))
                    .wrapping_add(seed.wrapping_mul(2_246_822_519));
                h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
                h ^= h >> 16;

                let color = Color::new(h as u8, (h >> 8) as u8, (h >> 16) as u8, 255);
                *cell = Cell::solid(color);
            }
        }

        Pace::Soon
    }
}
