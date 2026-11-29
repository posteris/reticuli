use crate::{
    common::position::Position,
    rendering::ansi::sequence::{Absolute, Column, Down, Left, Right, Row, Sequence, Up},
};

pub struct Shortest(pub Option<Position>, pub Position);
impl Sequence for Shortest {
    #[inline]
    fn encode(self, buffer: &mut Vec<u8>) {
        let to = self.1;
        let Some(from) = self.0 else {
            Absolute(to).encode(buffer);
            return;
        };

        if from == to {
            return;
        }

        let vertical = vertical_length(from.y(), to.y());
        let horizontal = horizontal_length(from.x(), to.x());

        if vertical + horizontal < Absolute(to).length() {
            encode_vertical(buffer, from.y(), to.y());
            encode_horizontal(buffer, from.x(), to.x());
        } else {
            Absolute(to).encode(buffer);
        }
    }

    #[inline]
    fn length(self) -> usize {
        let to = self.1;
        let Some(from) = self.0 else {
            return Absolute(to).length();
        };

        if from == to {
            return 0;
        }

        let relative = vertical_length(from.y(), to.y()) + horizontal_length(from.x(), to.x());
        let absolute = Absolute(to).length();

        if relative < absolute {
            relative
        } else {
            absolute
        }
    }
}

#[inline]
fn vertical_length(from: u16, to: u16) -> usize {
    if from == to {
        return 0;
    }

    let distance = to.abs_diff(from);
    let relative = Up(distance).length();
    let absolute = Row(to).length();

    if relative <= absolute {
        relative
    } else {
        absolute
    }
}

#[inline]
fn encode_vertical(buffer: &mut Vec<u8>, from: u16, to: u16) {
    if from == to {
        return;
    }

    let distance = to.abs_diff(from);
    let relative = Up(distance).length();
    let absolute = Row(to).length();

    if relative <= absolute {
        if to < from {
            Up(distance).encode(buffer)
        } else {
            Down(distance).encode(buffer)
        }
    } else {
        Row(to).encode(buffer)
    }
}

#[inline]
fn horizontal_length(from: u16, to: u16) -> usize {
    if from == to {
        return 0;
    }

    let distance = to.abs_diff(from);
    let relative = Left(distance).length();
    let absolute = Column(to).length();

    if relative <= absolute {
        relative
    } else {
        absolute
    }
}

#[inline]
fn encode_horizontal(buffer: &mut Vec<u8>, from: u16, to: u16) {
    if from == to {
        return;
    }

    let distance = to.abs_diff(from);
    let relative = Left(distance).length();
    let absolute = Column(to).length();

    if relative <= absolute {
        if to < from {
            Left(distance).encode(buffer)
        } else {
            Right(distance).encode(buffer)
        }
    } else {
        Column(to).encode(buffer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_matches_encoded_bytes() {
        let origin = Position::ZERO;
        let cases = [
            (None, Position::new(1, 2)),
            (Some(origin), origin),
            (Some(origin), Position::new(1, 2)),
            (Some(Position::new(5, 9)), Position::new(2, 1)),
            (Some(Position::new(2, 1)), Position::new(9, 5)),
        ];

        for (from, to) in cases {
            let mut buffer = Vec::new();
            Shortest(from, to).encode(&mut buffer);
            assert_eq!(Shortest(from, to).length(), buffer.len());
        }
    }
}
