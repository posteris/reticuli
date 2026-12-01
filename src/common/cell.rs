use crate::common::{color::Color, glyph::Glyph};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    foreground: Color,
    background: Color,
    glyph: Glyph,
}

impl Cell {
    pub const EMPTY: Self = Self::new(Color::BLACK, Color::BLACK, Glyph::SPACE);

    #[inline]
    pub const fn new(foreground: Color, background: Color, glyph: Glyph) -> Self {
        Self {
            foreground,
            background,
            glyph,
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
