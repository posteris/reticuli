use crate::common::position::Position;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    width: u16,
    height: u16,
}

impl Size {
    pub const ZERO: Self = Self::new(0, 0);
    pub const ONE: Self = Self::new(1, 1);

    #[inline]
    pub const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }

    #[inline]
    pub const fn width(self) -> u16 {
        self.width
    }

    #[inline]
    pub const fn height(self) -> u16 {
        self.height
    }

    #[inline]
    pub const fn area(self) -> u32 {
        self.width as u32 * self.height as u32
    }

    #[inline]
    pub const fn contains(&self, position: Position) -> bool {
        position.x() < self.width && position.y() < self.height
    }

    #[inline]
    pub const fn last(self) -> Position {
        Position::new(self.width.saturating_sub(1), self.height.saturating_sub(1))
    }

    #[inline]
    pub const fn max(self, other: Self) -> Self {
        let width = if self.width >= other.width {
            self.width
        } else {
            other.width
        };
        let height = if self.height >= other.height {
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
    use super::*;

    #[test]
    fn last_saturates_on_empty_dimensions() {
        assert_eq!(Size::new(0, 0).last(), Position::ZERO);
    }

    #[test]
    fn max_applies_componentwise() {
        assert_eq!(Size::new(0, 5).max(Size::ONE), Size::new(1, 5));
    }
}
