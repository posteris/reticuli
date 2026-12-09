#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shape<const D: usize>(pub [usize; D]);
impl<const D: usize> Shape<D> {
    #[inline]
    pub fn size(&self) -> usize {
        self.0.iter().product()
    }

    #[inline]
    pub fn dimension(&self, dimension: usize) -> usize {
        self.0[dimension]
    }
}
