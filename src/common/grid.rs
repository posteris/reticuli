use super::{cell::Cell, position::Position, row::Row, size::Size};
use std::ops::{Index, IndexMut};

/// A row-major grid of cells over any storage.
///
/// It defaults to an owned `Vec` when unspecified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grid<S = Vec<Cell>> {
    size: Size,
    cells: S,
}

/// A View of a Grid that's backed by a borrowed slice.
pub type View<'a> = Grid<&'a [Cell]>;
/// A mutable View of a Grid that's backed by a borrowed mutable slice.
pub type ViewMut<'a> = Grid<&'a mut [Cell]>;

impl<S: AsRef<[Cell]>> Grid<S> {
    /// Wraps `cells` as a Grid.
    ///
    /// It returns `None` if cell count doesn't match `size` area.
    ///
    /// ```
    /// use reticuli::common::{cell::Cell, grid::Grid, size::Size};
    ///
    /// let size = Size::try_new(2, 2).unwrap();
    /// assert!(Grid::from_cells([Cell::EMPTY; 4], size).is_some());
    /// assert!(Grid::from_cells([Cell::EMPTY; 3], size).is_none());
    /// ```
    #[inline]
    pub fn from_cells(cells: S, size: Size) -> Option<Self> {
        (cells.as_ref().len() == size.area() as usize).then_some(Self { cells, size })
    }

    #[inline]
    pub fn size(&self) -> Size {
        self.size
    }

    #[inline]
    pub fn cells(&self) -> &[Cell] {
        self.cells.as_ref()
    }

    #[inline]
    pub fn view(&self) -> View<'_> {
        let size = self.size;
        let cells = self.cells();
        Grid { size, cells }
    }

    #[inline]
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &Row> {
        let width = usize::from(self.size.width());
        self.cells().chunks_exact(width).map(Row::from_slice)
    }

    #[inline]
    pub fn row(&self, y: u16) -> Option<&Row> {
        self.rows().nth(usize::from(y))
    }

    #[inline]
    pub fn diff<T: AsRef<[Cell]>>(&self, base: &Grid<T>) -> impl Iterator<Item = (Position, Cell)> {
        // Report this through Diagnostics once a Logger is ready. #TODO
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

impl<S: AsRef<[Cell]>> Index<u16> for Grid<S> {
    type Output = Row;
    #[inline]
    fn index(&self, y: u16) -> &Self::Output {
        self.row(y).expect("y was out of bounds")
    }
}

impl<S: AsRef<[Cell]> + AsMut<[Cell]>> Grid<S> {
    #[inline]
    pub fn cells_mut(&mut self) -> &mut [Cell] {
        self.cells.as_mut()
    }

    #[inline]
    pub fn view_mut(&mut self) -> ViewMut<'_> {
        let size = self.size;
        let cells = self.cells_mut();
        Grid { size, cells }
    }

    #[inline]
    pub fn rows_mut(&mut self) -> impl ExactSizeIterator<Item = &mut Row> {
        let width = usize::from(self.size.width());
        self.cells_mut()
            .chunks_exact_mut(width)
            .map(Row::from_slice_mut)
    }

    #[inline]
    pub fn row_mut(&mut self, y: u16) -> Option<&mut Row> {
        self.rows_mut().nth(usize::from(y))
    }

    /// Copies from `source` onto this Grid.
    ///
    /// It reads from source at `source_start`
    /// and writes in this Grid at `target_start`,
    /// everything that doesn't fit gets clipped.
    ///
    /// ```
    /// use reticuli::common::{cell::Cell, color::Color, grid::Grid, position::Position, size::Size};
    ///
    /// let red = Cell::solid(Color::new(255, 0, 0, 255));
    /// let source = Grid::from_cells([red; 2], Size::try_new(2, 1).unwrap()).unwrap();
    /// let mut target = Grid::new(Size::try_new(4, 1).unwrap());
    ///
    /// target.blit(&source, Position::ZERO, Position::new(2, 0));
    ///
    /// assert_eq!(target.cells(), [Cell::EMPTY, Cell::EMPTY, red, red]);
    /// ```
    #[inline]
    pub fn blit<T: AsRef<[Cell]>>(
        &mut self,
        source: &Grid<T>,
        source_start: Position,
        target_start: Position,
    ) {
        let width = source
            .size
            .width()
            .saturating_sub(source_start.x())
            .min(self.size.width().saturating_sub(target_start.x()));
        let height = source
            .size
            .height()
            .saturating_sub(source_start.y())
            .min(self.size.height().saturating_sub(target_start.y()));

        if width == 0 || height == 0 {
            return;
        }

        let targets = self
            .rows_mut()
            .skip(usize::from(target_start.y()))
            .take(usize::from(height));
        let sources = source
            .rows()
            .skip(usize::from(source_start.y()))
            .take(usize::from(height));

        let width = usize::from(width);
        let from_x = usize::from(source_start.x());
        let to_x = usize::from(target_start.x());

        for (target, source) in targets.zip(sources) {
            target.cells_mut()[to_x..to_x + width]
                .copy_from_slice(&source.cells()[from_x..from_x + width]);
        }
    }
}

impl<S: AsRef<[Cell]> + AsMut<[Cell]>> IndexMut<u16> for Grid<S> {
    #[inline]
    fn index_mut(&mut self, y: u16) -> &mut Self::Output {
        self.row_mut(y).expect("y was out of bounds")
    }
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
}
