use super::{Indexer, Shape};
use std::ops::{Index, IndexMut};

pub struct Matrix<const D: usize, T> {
    shape: Shape<D>,
    data: Vec<T>,
}

impl<const D: usize, T: Clone> Matrix<D, T> {
    #[inline]
    pub fn new(shape: Shape<D>, default: T) -> Self {
        let data = vec![default; shape.size()];
        Self { shape, data }
    }
}

impl<const D: usize, T> Matrix<D, T> {
    #[inline]
    pub fn shape(&self) -> Shape<D> {
        self.shape
    }

    #[inline]
    pub fn as_slice(&self) -> &[T] {
        &self.data
    }

    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.data
    }

    #[inline]
    pub fn get<I: Indexer<D, T>>(&self, index: I) -> Option<&I::Output> {
        index.get(self)
    }

    #[inline]
    pub fn get_mut<I: Indexer<D, T>>(&mut self, index: I) -> Option<&mut I::Output> {
        index.get_mut(self)
    }
}

impl<const D: usize, T, I: Indexer<D, T>> Index<I> for Matrix<D, T> {
    type Output = I::Output;
    #[inline]
    fn index(&self, index: I) -> &Self::Output {
        index.index(self)
    }
}

impl<const D: usize, T, I: Indexer<D, T>> IndexMut<I> for Matrix<D, T> {
    #[inline]
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        index.index_mut(self)
    }
}
