use super::cell::Cell;
use std::ops::{Index, IndexMut};

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq)]
pub struct Row([Cell]);

impl Row {
    /// Views a slice of cells as a [`Row`], without copying.
    ///
    /// ```
    /// use reticuli::common::{cell::Cell, row::Row};
    ///
    /// let cells = [Cell::EMPTY; 4];
    /// let row = Row::from_slice(&cells);
    ///
    /// assert_eq!(row.cells().as_ptr(), cells.as_ptr());
    /// assert_eq!(row.cells().len(), 4);
    /// ```
    #[inline]
    pub fn from_slice(cells: &[Cell]) -> &Row {
        // SAFETY: Row is #[repr(transparent)] over [Cell]
        unsafe { &*(cells as *const [Cell] as *const Row) }
    }

    /// Views a mutable slice of cells as a [`Row`], without copying.
    ///
    /// ```
    /// use reticuli::common::{cell::Cell, color::Color, row::Row};
    ///
    /// let red = Cell::solid(Color::new(255, 0, 0, 255));
    /// let mut cells = [Cell::EMPTY; 4];
    ///
    /// let row = Row::from_slice_mut(&mut cells);
    /// row[2] = red;
    ///
    /// assert_eq!(cells, [Cell::EMPTY, Cell::EMPTY, red, Cell::EMPTY]);
    /// ```
    #[inline]
    pub fn from_slice_mut(cells: &mut [Cell]) -> &mut Row {
        // SAFETY: Row is #[repr(transparent)] over [Cell]
        unsafe { &mut *(cells as *mut [Cell] as *mut Row) }
    }

    #[inline]
    pub fn cells(&self) -> &[Cell] {
        &self.0
    }

    #[inline]
    pub fn cells_mut(&mut self) -> &mut [Cell] {
        &mut self.0
    }

    #[inline]
    pub fn cell(&self, x: u16) -> Option<&Cell> {
        self.cells().get(usize::from(x))
    }

    #[inline]
    pub fn cell_mut(&mut self, x: u16) -> Option<&mut Cell> {
        self.cells_mut().get_mut(usize::from(x))
    }

    #[inline]
    pub fn diff(&self, base: &Row) -> impl Iterator<Item = (u16, Cell)> {
        self.cells()
            .iter()
            .zip(base.cells())
            .enumerate()
            .filter(|(_, (curr, base))| curr != base)
            .map(|(x, (&curr, _))| (x as u16, curr))
    }
}

impl Index<u16> for Row {
    type Output = Cell;
    #[inline]
    fn index(&self, x: u16) -> &Self::Output {
        self.cell(x).expect("x was out of bounds")
    }
}

impl IndexMut<u16> for Row {
    #[inline]
    fn index_mut(&mut self, x: u16) -> &mut Self::Output {
        self.cell_mut(x).expect("x was out of bounds")
    }
}
