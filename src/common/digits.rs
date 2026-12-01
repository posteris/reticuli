pub trait Digits<const N: usize> {
    fn ascii(self) -> [u8; N];
    fn count(self) -> usize;
}

impl Digits<3> for u8 {
    #[inline]
    fn ascii(self) -> [u8; 3] {
        static LOOKUP_U8: [[u8; 3]; 256] = {
            let mut table = [[0; 3]; 256];
            let mut i = 0;
            while i < 256 {
                table[i] = [
                    b'0' + (i / 100 % 10) as u8,
                    b'0' + (i / 10 % 10) as u8,
                    b'0' + (i % 10) as u8,
                ];
                i += 1;
            }
            table
        };

        LOOKUP_U8[self as usize]
    }

    #[inline]
    fn count(self) -> usize {
        1 + (self >= 10) as usize + (self >= 100) as usize
    }
}

impl Digits<5> for u16 {
    #[inline]
    fn ascii(self) -> [u8; 5] {
        [
            b'0' + (self / 10000) as u8,
            b'0' + (self / 1000 % 10) as u8,
            b'0' + (self / 100 % 10) as u8,
            b'0' + (self / 10 % 10) as u8,
            b'0' + (self % 10) as u8,
        ]
    }

    #[inline]
    fn count(self) -> usize {
        1 + (self >= 10) as usize
            + (self >= 100) as usize
            + (self >= 1000) as usize
            + (self >= 10_000) as usize
    }
}
