use super::{cell::Cell, position::Position, row::Row, size::Size};
use std::ops::{Index, IndexMut};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    cells: Vec<Cell>,
    size: Size,
}

impl Grid {
    #[inline]
    pub fn new(size: Size) -> Self {
        let area = size.area() as usize;
        let cells = vec![Cell::EMPTY; area];
        Self { size, cells }
    }

    #[inline]
    pub fn resize(&mut self, new_size: Size) {
        if new_size == self.size {
            return;
        }

        self.cells.clear();
        let area = new_size.area() as usize;
        self.cells.resize(area, Cell::EMPTY);
        self.size = new_size;
    }

    #[inline]
    pub fn size(&self) -> Size {
        self.size
    }

    #[inline]
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    #[inline]
    pub fn cells_mut(&mut self) -> &mut [Cell] {
        &mut self.cells
    }

    #[inline]
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &Row> {
        let width = usize::from(self.size.width());
        self.cells.chunks_exact(width).map(Row::from_slice)
    }

    #[inline]
    pub fn rows_mut(&mut self) -> impl ExactSizeIterator<Item = &mut Row> {
        let width = usize::from(self.size.width());
        self.cells.chunks_exact_mut(width).map(Row::from_slice_mut)
    }

    #[inline]
    pub fn row(&self, y: u16) -> Option<&Row> {
        self.rows().nth(usize::from(y))
    }

    #[inline]
    pub fn row_mut(&mut self, y: u16) -> Option<&mut Row> {
        self.rows_mut().nth(usize::from(y))
    }

    #[inline]
    pub fn diff(&self, base: &Grid) -> impl Iterator<Item = (Position, Cell)> {
        // Report this through Diagnostics once a Logger is ready.
        debug_assert_eq!(self.size(), base.size());

        self.rows()
            .zip(base.rows())
            .enumerate()
            .filter(|(_, (curr, base))| curr != base)
            .flat_map(|(y, (curr, base))| {
                curr.diff(base)
                    .map(move |(x, cell)| (Position::new(x, y as u16), cell))
            })
    }
}

impl Index<u16> for Grid {
    type Output = Row;
    #[inline]
    fn index(&self, y: u16) -> &Self::Output {
        self.row(y).expect("y was out of bounds")
    }
}

impl IndexMut<u16> for Grid {
    #[inline]
    fn index_mut(&mut self, y: u16) -> &mut Self::Output {
        self.row_mut(y).expect("y was out of bounds")
    }
}
