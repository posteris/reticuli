use crate::{common::bitset::Bitset, rendering::grid::Grid};

pub struct Frame {
    dirt: Bitset,
    grid: Grid,
}

impl Frame {
    #[inline]
    pub fn grid(&self) -> &Grid {
        &self.grid
    }
}
