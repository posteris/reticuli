use super::cell::Cell;
use std::ops::{Index, IndexMut};

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq)]
pub struct Row([Cell]);

impl From<&[Cell]> for &Row {
    #[inline]
    fn from(cells: &[Cell]) -> Self {
        unsafe { &*(cells as *const [Cell] as *const Self) }
    }
}

impl From<&mut [Cell]> for &mut Row {
    #[inline]
    fn from(cells: &mut [Cell]) -> Self {
        unsafe { &mut *(cells as *mut [Cell] as *mut Self) }
    }
}

impl Row {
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
