use super::{FlatIndex, Matrix};

pub type Row<T> = [T];
pub type Grid<T> = Matrix<2, T>;
impl<T> Grid<T> {
    #[inline]
    pub fn row_count(&self) -> usize {
        self.shape().dimension(0)
    }

    #[inline]
    pub fn column_count(&self) -> usize {
        self.shape().dimension(1)
    }

    #[inline]
    pub fn row(&self, row: usize) -> &Row<T> {
        let start = FlatIndex(row * self.column_count());
        let end = FlatIndex((row + 1) * self.column_count());
        &self[start..end]
    }

    #[inline]
    pub fn row_mut(&mut self, row: usize) -> &mut Row<T> {
        let start = FlatIndex(row * self.column_count());
        let end = FlatIndex((row + 1) * self.column_count());
        &mut self[start..end]
    }

    #[inline]
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &Row<T>> {
        let columns = self.column_count();
        self.as_slice().chunks_exact(columns)
    }

    #[inline]
    pub fn rows_mut(&mut self) -> impl ExactSizeIterator<Item = &mut Row<T>> {
        let columns = self.column_count();
        self.as_mut_slice().chunks_exact_mut(columns)
    }
}
