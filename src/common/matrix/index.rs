use super::{Matrix, Shape};
use std::ops::Range;

pub trait Indexer<const D: usize, T> {
    type Output: ?Sized;
    fn get(self, matrix: &Matrix<D, T>) -> Option<&Self::Output>;
    fn get_mut(self, matrix: &mut Matrix<D, T>) -> Option<&mut Self::Output>;
    fn index(self, matrix: &Matrix<D, T>) -> &Self::Output;
    fn index_mut(self, matrix: &mut Matrix<D, T>) -> &mut Self::Output;
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct FlatIndex(pub usize);
impl<const D: usize, T> Indexer<D, T> for FlatIndex {
    type Output = T;
    #[inline]
    fn get(self, matrix: &Matrix<D, T>) -> Option<&Self::Output> {
        matrix.as_slice().get(self.0)
    }
    #[inline]
    fn get_mut(self, matrix: &mut Matrix<D, T>) -> Option<&mut Self::Output> {
        matrix.as_mut_slice().get_mut(self.0)
    }
    #[inline]
    fn index(self, matrix: &Matrix<D, T>) -> &Self::Output {
        &matrix.as_slice()[self.0]
    }
    #[inline]
    fn index_mut(self, matrix: &mut Matrix<D, T>) -> &mut Self::Output {
        &mut matrix.as_mut_slice()[self.0]
    }
}

impl<const D: usize, T> Indexer<D, T> for Range<FlatIndex> {
    type Output = [T];
    #[inline]
    fn get(self, matrix: &Matrix<D, T>) -> Option<&[T]> {
        matrix.as_slice().get(self.start.0..self.end.0)
    }
    #[inline]
    fn get_mut(self, matrix: &mut Matrix<D, T>) -> Option<&mut [T]> {
        matrix.as_mut_slice().get_mut(self.start.0..self.end.0)
    }
    #[inline]
    fn index(self, matrix: &Matrix<D, T>) -> &[T] {
        &matrix.as_slice()[self.start.0..self.end.0]
    }
    #[inline]
    fn index_mut(self, matrix: &mut Matrix<D, T>) -> &mut [T] {
        &mut matrix.as_mut_slice()[self.start.0..self.end.0]
    }
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MultiIndex<const D: usize>(pub [usize; D]);
impl<const D: usize> Default for MultiIndex<D> {
    #[inline]
    fn default() -> Self {
        Self([0; D])
    }
}

impl<const D: usize> MultiIndex<D> {
    #[inline]
    pub fn to_flat(self, shape: Shape<D>) -> Option<FlatIndex> {
        shape
            .0
            .iter()
            .zip(self.0.iter())
            .try_fold(0usize, |acc, (&dim, &idx)| {
                (idx < dim).then(|| acc * dim + idx)
            })
            .map(FlatIndex)
    }
}

impl<const D: usize, T> Indexer<D, T> for MultiIndex<D> {
    type Output = T;
    #[inline]
    fn get(self, matrix: &Matrix<D, T>) -> Option<&Self::Output> {
        self.to_flat(matrix.shape())?.get(matrix)
    }
    #[inline]
    fn get_mut(self, matrix: &mut Matrix<D, T>) -> Option<&mut Self::Output> {
        self.to_flat(matrix.shape())?.get_mut(matrix)
    }
    #[inline]
    fn index(self, matrix: &Matrix<D, T>) -> &Self::Output {
        self.to_flat(matrix.shape())
            .expect("index out of bounds")
            .index(matrix)
    }
    #[inline]
    fn index_mut(self, matrix: &mut Matrix<D, T>) -> &mut Self::Output {
        self.to_flat(matrix.shape())
            .expect("index out of bounds")
            .index_mut(matrix)
    }
}
