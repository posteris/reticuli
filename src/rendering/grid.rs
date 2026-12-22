use crate::common::{cell::Cell, position::Position, size::Size};

pub struct Grid {
    cells: Vec<Cell>,
    size: Size,
}

impl Grid {
    #[inline]
    pub fn index(&self, position: Position) -> Option<usize> {
        let x = usize::from(position.x());
        let y = usize::from(position.y());
        let width = usize::from(self.size.width());
        self.size.contains(position).then(|| y * width + x)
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
    pub fn get(&self, position: Position) -> Option<&Cell> {
        self.index(position).map(|i| &self.cells[i])
    }

    #[inline]
    pub fn rows(&self) -> impl Iterator<Item = &[Cell]> {
        let width = usize::from(self.size.width());
        self.cells.chunks_exact(width)
    }
}
