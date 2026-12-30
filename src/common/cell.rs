use crate::common::{color::Color, glyph::Glyph};

#[repr(C, align(4))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    foreground: Color,
    glyph: Glyph,
    background: Color,
    _pad: u8,
}

impl Cell {
    pub const EMPTY: Self = Self::new(Color::BLACK, Color::BLACK, Glyph::SPACE);

    #[inline]
    pub const fn new(foreground: Color, background: Color, glyph: Glyph) -> Self {
        Self {
            foreground,
            background,
            glyph,
            _pad: 0,
        }
    }

    #[inline]
    pub const fn solid(color: Color) -> Self {
        Self::new(Color::BLACK, color, Glyph::SPACE)
    }

    #[inline]
    pub const fn foreground(&self) -> Color {
        self.foreground
    }

    #[inline]
    pub const fn background(&self) -> Color {
        self.background
    }

    #[inline]
    pub const fn glyph(&self) -> Glyph {
        self.glyph
    }
}
