use crate::common::{color::Color, digits::Digits, position::Position};

pub trait Sequence {
    fn encode(self, buffer: &mut Vec<u8>);
    fn length(self) -> usize;
}

#[inline]
fn push_digits<const N: usize>(buffer: &mut Vec<u8>, value: impl Digits<N> + Copy) {
    let ascii = value.ascii();
    let count = value.count();

    buffer.extend_from_slice(&ascii[N - count..]);
}

pub enum Control {
    Alternate(bool),
    Cursor(bool),
    Clear,
    Reset,
}

impl Control {
    #[inline]
    pub fn slice(self) -> &'static [u8] {
        match self {
            Self::Alternate(true) => b"\x1b[?1049h",
            Self::Alternate(false) => b"\x1b[?1049l",
            Self::Cursor(true) => b"\x1b[?25h",
            Self::Cursor(false) => b"\x1b[?25l",
            Self::Clear => b"\x1b[2J",
            Self::Reset => b"\x1b[0m",
        }
    }
}

impl Sequence for Control {
    #[inline]
    fn encode(self, buffer: &mut Vec<u8>) {
        buffer.extend_from_slice(self.slice());
    }

    #[inline]
    fn length(self) -> usize {
        match self {
            Self::Alternate(_) => 8,
            Self::Cursor(_) => 6,
            Self::Clear | Self::Reset => 4,
        }
    }
}

pub enum Style {
    Foreground(Color),
    Background(Color),
}

impl Sequence for Style {
    #[inline]
    fn encode(self, buffer: &mut Vec<u8>) {
        let (prefix, color) = match self {
            Self::Foreground(color) => (b"\x1b[38;2;", color),
            Self::Background(color) => (b"\x1b[48;2;", color),
        };

        buffer.extend_from_slice(prefix);
        push_digits(buffer, color.r());
        buffer.push(b';');
        push_digits(buffer, color.g());
        buffer.push(b';');
        push_digits(buffer, color.b());
        buffer.push(b'm');
    }

    #[inline]
    fn length(self) -> usize {
        let color = match self {
            Self::Foreground(color) => color,
            Self::Background(color) => color,
        };

        10 + color.r().count() + color.g().count() + color.b().count()
    }
}

#[derive(Clone, Copy)]
pub enum Motion {
    Absolute(Position),
    Column(u16),
    Row(u16),
    Up(u16),
    Down(u16),
    Right(u16),
    Left(u16),
}

impl Sequence for Motion {
    #[inline]
    fn encode(self, buffer: &mut Vec<u8>) {
        match self {
            Self::Absolute(Position::ZERO) => buffer.extend_from_slice(b"\x1b[H"),
            Self::Absolute(position) => {
                let col = position.x().saturating_add(1);
                let row = position.y().saturating_add(1);
                buffer.extend_from_slice(b"\x1b[");
                push_digits(buffer, row);
                buffer.push(b';');
                push_digits(buffer, col);
                buffer.push(b'H');
            }
            Self::Column(0) => buffer.extend_from_slice(b"\x1b[G"),
            Self::Column(col) => {
                let col = col.saturating_add(1);
                buffer.extend_from_slice(b"\x1b[");
                push_digits(buffer, col);
                buffer.push(b'G');
            }
            Self::Row(0) => buffer.extend_from_slice(b"\x1b[d"),
            Self::Row(row) => {
                let row = row.saturating_add(1);
                buffer.extend_from_slice(b"\x1b[");
                push_digits(buffer, row);
                buffer.push(b'd');
            }
            Self::Up(0) | Self::Up(1) => buffer.extend_from_slice(b"\x1b[A"),
            Self::Up(count) => {
                buffer.extend_from_slice(b"\x1b[");
                push_digits(buffer, count);
                buffer.push(b'A');
            }
            Self::Down(0) | Self::Down(1) => buffer.extend_from_slice(b"\x1b[B"),
            Self::Down(count) => {
                buffer.extend_from_slice(b"\x1b[");
                push_digits(buffer, count);
                buffer.push(b'B');
            }
            Self::Right(0) | Self::Right(1) => buffer.extend_from_slice(b"\x1b[C"),
            Self::Right(count) => {
                buffer.extend_from_slice(b"\x1b[");
                push_digits(buffer, count);
                buffer.push(b'C');
            }
            Self::Left(0) | Self::Left(1) => buffer.extend_from_slice(b"\x1b[D"),
            Self::Left(count) => {
                buffer.extend_from_slice(b"\x1b[");
                push_digits(buffer, count);
                buffer.push(b'D');
            }
        }
    }

    #[inline]
    fn length(self) -> usize {
        match self {
            Self::Absolute(Position::ZERO)
            | Self::Column(0)
            | Self::Row(0)
            | Self::Up(0)
            | Self::Up(1)
            | Self::Down(0)
            | Self::Down(1)
            | Self::Right(0)
            | Self::Right(1)
            | Self::Left(0)
            | Self::Left(1) => 3,
            Self::Absolute(position) => {
                4 + position.x().saturating_add(1).count() + position.y().saturating_add(1).count()
            }
            Self::Column(value) | Self::Row(value) => 3 + value.saturating_add(1).count(),
            Self::Up(count) | Self::Down(count) | Self::Right(count) | Self::Left(count) => {
                3 + count.count()
            }
        }
    }
}

impl Motion {
    #[inline]
    pub fn encode_shortest(buffer: &mut Vec<u8>, from: Option<Position>, to: Position) {
        let Some(from) = from else {
            Self::Absolute(to).encode(buffer);
            return;
        };

        if from == to {
            return;
        }

        let vertical = if from.y() == to.y() {
            None
        } else {
            let distance = to.y().abs_diff(from.y());
            let relative = if to.y() < from.y() {
                Self::Up(distance)
            } else {
                Self::Down(distance)
            };
            let absolute = Self::Row(to.y());

            Some(if relative.length() <= absolute.length() {
                relative
            } else {
                absolute
            })
        };

        let horizontal = if from.x() == to.x() {
            None
        } else {
            let distance = to.x().abs_diff(from.x());
            let relative = if to.x() < from.x() {
                Self::Left(distance)
            } else {
                Self::Right(distance)
            };
            let absolute = Self::Column(to.x());

            Some(if relative.length() <= absolute.length() {
                relative
            } else {
                absolute
            })
        };

        let absolute = Self::Absolute(to);
        let relative = vertical.map_or(0, |motion| motion.length())
            + horizontal.map_or(0, |motion| motion.length());

        if relative < absolute.length() {
            if let Some(motion) = vertical {
                motion.encode(buffer);
            }
            if let Some(motion) = horizontal {
                motion.encode(buffer);
            }
        } else {
            absolute.encode(buffer);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_absolute_move_without_origin() {
        let mut buffer = Vec::new();
        Motion::encode_shortest(&mut buffer, None, Position::new(1, 2));

        assert_eq!(buffer, b"\x1b[3;2H");
    }

    #[test]
    fn encodes_nothing_for_same_position() {
        let mut buffer = Vec::new();
        Motion::encode_shortest(&mut buffer, Some(Position::new(4, 7)), Position::new(4, 7));

        assert!(buffer.is_empty());
    }

    #[test]
    fn prefers_absolute_when_relative_is_not_shorter() {
        let mut buffer = Vec::new();
        Motion::encode_shortest(&mut buffer, Some(Position::ZERO), Position::new(1, 2));

        assert_eq!(buffer, b"\x1b[3;2H");
    }

    #[test]
    fn prefers_relative_when_shorter() {
        let mut buffer = Vec::new();
        Motion::encode_shortest(
            &mut buffer,
            Some(Position::new(60_000, 60_000)),
            Position::new(60_001, 60_001),
        );

        assert_eq!(buffer, b"\x1b[B\x1b[C");
    }

    #[test]
    fn mixes_relative_and_absolute_axes() {
        let mut buffer = Vec::new();
        Motion::encode_shortest(
            &mut buffer,
            Some(Position::new(0, 60_000)),
            Position::new(60_001, 60_001),
        );

        assert_eq!(buffer, b"\x1b[B\x1b[60001C");
    }

    #[test]
    fn moves_on_one_axis() {
        let mut buffer = Vec::new();
        Motion::encode_shortest(&mut buffer, Some(Position::new(5, 5)), Position::new(9, 5));

        assert_eq!(buffer, b"\x1b[4C");
    }
}
