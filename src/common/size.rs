use std::num::NonZeroU16;

use crate::common::position::Position;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    width: NonZeroU16,
    height: NonZeroU16,
}

impl Size {
    pub const MIN: Self = Self::new(NonZeroU16::MIN, NonZeroU16::MIN);

    #[inline]
    pub const fn new(width: NonZeroU16, height: NonZeroU16) -> Self {
        Self { width, height }
    }

    #[inline]
    /// Tries to create a Size from u16s, but returns None if one of them is zero.
    pub const fn try_new(width: u16, height: u16) -> Option<Self> {
        match (NonZeroU16::new(width), NonZeroU16::new(height)) {
            (Some(width), Some(height)) => Some(Self { width, height }),
            _ => None,
        }
    }

    #[inline]
    pub const fn width(self) -> u16 {
        self.width.get()
    }

    #[inline]
    pub const fn height(self) -> u16 {
        self.height.get()
    }

    #[inline]
    /// Calculates the area of this Size, multiplying width by height.
    pub const fn area(self) -> u32 {
        self.width() as u32 * self.height() as u32
    }

    #[inline]
    /// Checks if a Position is contained in this Size.
    pub const fn contains(&self, position: Position) -> bool {
        // Does not need to check lower bounds as Size is treated like a Rect positioned at (0, 0).
        position.x() < self.width() && position.y() < self.height()
    }

    #[inline]
    /// Calculates the last Position possible in this Size.
    pub const fn last(self) -> Position {
        Position::new(
            self.width().saturating_sub(1),
            self.height().saturating_sub(1),
        )
    }

    #[inline]
    /// Returns the bigger Size between this and other.
    pub const fn max(self, other: Self) -> Self {
        let width = if self.width() >= other.width() {
            self.width
        } else {
            other.width
        };
        let height = if self.height() >= other.height() {
            self.height
        } else {
            other.height
        };

        Self::new(width, height)
    }
}

impl From<Size> for (u16, u16) {
    fn from(size: Size) -> Self {
        (size.width(), size.height())
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU16;

    use super::*;

    fn size(width: u16, height: u16) -> Size {
        Size::new(
            NonZeroU16::new(width).unwrap(),
            NonZeroU16::new(height).unwrap(),
        )
    }

    #[test]
    fn min_is_one_by_one() {
        assert_eq!(Size::MIN.width(), 1);
        assert_eq!(Size::MIN.height(), 1);
    }

    #[test]
    fn max_applies_componentwise() {
        assert_eq!(size(2, 5).max(size(1, 6)), size(2, 6));
    }
}
