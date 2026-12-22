#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Word(u64);

impl Word {
    pub const EMPTY: Self = Self(0);
    pub const FULL: Self = Self(u64::MAX);
    pub const BITS: usize = u64::BITS as usize;

    /// Returns the index of the `Word` containing the given `bit`.
    ///
    /// # Examples
    ///
    /// ```
    /// assert_eq!(Word::index(0), 0);
    /// assert_eq!(Word::index(63), 0);
    /// assert_eq!(Word::index(64), 1);
    /// ```
    #[inline]
    pub const fn index(bit: usize) -> usize {
        bit / Self::BITS
    }

    /// Returns the bit offset within a `Word` for the given `bit`.
    ///
    /// # Examples
    ///
    /// ```
    /// assert_eq!(Word::offset(0), 0);
    /// assert_eq!(Word::offset(63), 63);
    /// assert_eq!(Word::offset(64), 0);
    /// ```
    #[inline]
    pub const fn offset(bit: usize) -> usize {
        bit % Self::BITS
    }

    /// Returns the minimum number of words needed to store `len` bits.
    ///
    /// # Examples
    ///
    /// ```
    /// assert_eq!(Word::count(0), 0);
    /// assert_eq!(Word::count(1), 1);
    /// assert_eq!(Word::count(64), 1);
    /// assert_eq!(Word::count(65), 2);
    /// ```
    #[inline]
    pub const fn count(len: usize) -> usize {
        len.div_ceil(Self::BITS)
    }

    #[inline]
    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    #[inline]
    pub const fn bits(self) -> u64 {
        self.0
    }

    #[inline]
    pub const fn any(self) -> bool {
        self.0 != 0
    }

    #[inline]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[inline]
    pub const fn from_bit(bit: usize) -> Self {
        Self(1u64 << bit)
    }

    #[inline]
    pub const fn contains(self, bit: usize) -> bool {
        self.0 & (1u64 << bit) != 0
    }

    #[inline]
    pub const fn insert(&mut self, bit: usize) {
        self.0 = self.0 | (1u64 << bit);
    }

    #[inline]
    pub const fn remove(&mut self, bit: usize) {
        self.0 = self.0 & !(1u64 << bit);
    }

    #[inline]
    pub const fn count_ones(self) -> usize {
        self.0.count_ones() as usize
    }

    #[inline]
    pub const fn lowest(self) -> Option<usize> {
        if self.0 == 0 {
            None
        } else {
            Some(self.0.trailing_zeros() as usize)
        }
    }

    #[inline]
    pub const fn without_lowest(self) -> Self {
        if self.0 == 0 {
            Self::EMPTY
        } else {
            Self(self.0 & (self.0 - 1))
        }
    }

    #[inline]
    pub fn iter_set_bits(self, base: usize) -> impl Iterator<Item = usize> {
        let mut remaining = self;

        std::iter::from_fn(move || {
            let bit = remaining.lowest()?;
            remaining = remaining.without_lowest();
            Some(base + bit)
        })
    }

    #[inline]
    pub const fn mask_below(bit: usize) -> Self {
        if bit >= Self::BITS {
            Self::FULL
        } else {
            Self((1u64 << bit) - 1)
        }
    }

    #[inline]
    pub const fn mask_through(bit: usize) -> Self {
        Self::mask_below(bit.saturating_add(1))
    }

    #[inline]
    pub const fn mask_from(bit: usize) -> Self {
        if bit >= Self::BITS {
            Self::EMPTY
        } else {
            Self(u64::MAX << bit)
        }
    }

    #[inline]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[inline]
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    #[inline]
    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    #[inline]
    pub const fn complement(self) -> Self {
        Self(!self.0)
    }
}
