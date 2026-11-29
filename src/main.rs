use reticuli::{
    common::size::Size,
    diagnostics::checker::Checker,
    rendering::{ansi::terminal::Terminal, gpu::Window},
};

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--window") => {
            let mut painter = Checker::new();
            Window::new(Size::new(80, 40)).run(&mut painter).unwrap();
        }
        Some("--terminal") => {
            let mut painter = Checker::new();
            Terminal::new().unwrap().run(&mut painter).unwrap();
        }
        None => println!("Usage: reticuli --window | --terminal"),
        Some(_) => {}
    }
}
