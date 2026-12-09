use crate::common::{cell::Cell, position::Position};

pub trait Canvas {
    fn plot(&mut self, position: Position, cell: Cell);
}
