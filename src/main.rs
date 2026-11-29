use std::thread;

use reticuli::{
    common::size::Size,
    diagnostics::checker::Checker,
    rendering::{ansi::terminal::Terminal, gpu::Window},
};

fn main() {
    let handler = thread::spawn(|| {
        let mut painter = Checker::new();
        Terminal::new().unwrap().run(&mut painter).unwrap();
    });

    {
        let mut painter = Checker::new();
        Window::new(Size::new(80, 40)).run(&mut painter).unwrap();
    }

    handler.join().unwrap();
}
