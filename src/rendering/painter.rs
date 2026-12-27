use crate::{common::grid::Grid, rendering::pace::Pace};

pub trait Painter {
    fn paint(&mut self, frame: &mut Grid) -> Pace;
}
