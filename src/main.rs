use reticuli::{
    common::size::Size,
    diagnostics::checker::Checker,
    rendering::{ansi::Terminal, gpu::Window},
};

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--window") => {
            let size = Size::try_new(80, 40).unwrap();
            Window::new(Checker::new(), size).run().unwrap();
        }
        Some("--terminal") => {
            Terminal::new(Checker::new()).unwrap().run().unwrap();
        }
        Some(_) | None => println!("Usage: reticuli --window | --terminal"),
    }
}
