use std::num::NonZeroU16;

use reticuli::{
    common::size::Size,
    diagnostics::checker::Checker,
    rendering::{ansi::Terminal, gpu::Window},
};

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--window") => {
            let mut painter = Checker::new();
            let size = Size::new(NonZeroU16::new(80).unwrap(), NonZeroU16::new(40).unwrap());
            Window::new(size).run(&mut painter).unwrap();
        }
        Some("--terminal") => {
            let mut painter = Checker::new();
            Terminal::new().unwrap().run(&mut painter).unwrap();
        }
        Some(_) | None => println!("Usage: reticuli --window | --terminal"),
    }
}
