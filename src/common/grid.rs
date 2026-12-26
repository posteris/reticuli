use super::{cell::Cell, position::Position, size::Size};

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
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &[Cell]> {
        let width = usize::from(self.size.width());
        self.cells.chunks_exact(width)
    }

    #[inline]
    pub fn rows_mut(&mut self) -> impl ExactSizeIterator<Item = &mut [Cell]> {
        let width = usize::from(self.size.width());
        self.cells.chunks_exact_mut(width)
    }

    #[inline]
    pub fn row(&self, y: u16) -> Option<&[Cell]> {
        self.rows().nth(usize::from(y))
    }

    #[inline]
    pub fn row_mut(&mut self, y: u16) -> Option<&mut [Cell]> {
        self.rows_mut().nth(usize::from(y))
    }

    #[inline]
    pub fn get(&self, position: Position) -> Option<&Cell> {
        self.row(position.y())?.get(position.x() as usize)
    }

    #[inline]
    pub fn get_mut(&mut self, position: Position) -> Option<&mut Cell> {
        self.row_mut(position.y())?.get_mut(position.x() as usize)
    }
}
