#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
    codepoint: u8,
    _pad: [u8; 3],
}

impl Glyph {
    pub const SPACE: Self = Self::from_u8(b' ');

    #[inline]
    pub const fn from_u8(codepoint: u8) -> Self {
        let _pad = [0; 3];
        Self { codepoint, _pad }
    }

    #[inline]
    pub const fn codepoint(&self) -> u8 {
        self.codepoint
    }
}
