use std::{
    fs::File,
    io::Write,
    thread,
    time::{Duration, Instant},
};

use crate::{
    common::{
        cell::Cell,
        matrix::{Grid, Shape},
    },
    rendering::{
        ansi::{Result, platform::Platform, sequence::Control, writer::Writer},
        pace::Pace,
        painter::Painter,
    },
};

pub struct Terminal<P> {
    painter: P,
    canvas: Grid<Cell>,
    writer: Writer,
    output: File,
}

impl<P: Painter> Terminal<P> {
    #[inline]
    pub fn new(painter: P) -> Result<Self> {
        let mut output = Platform::get_terminal_file()?;
        let size = Platform::get_terminal_size(&output)?;

        let shape = Shape([size.height() as usize, size.width() as usize]);
        let canvas = Grid::new(shape, Cell::EMPTY);
        let writer = Writer::new(size);

        output.write_all(Control::Cursor(false).slice())?;
        output.write_all(Control::Alternate(true).slice())?;
        output.write_all(Control::Clear.slice())?;

        Ok(Self {
            painter,
            canvas,
            writer,
            output,
        })
    }

    #[inline]
    pub fn run(mut self) -> Result<()> {
        const WAIT_POLL_INTERVAL: Duration = Duration::from_millis(50);

        loop {
            let size = Platform::get_terminal_size(&self.output)?;
            if self.canvas.size() != size {
                self.canvas.resize(size);
                self.writer.resize(size);
            }

            let pace = self.painter.paint(&mut self.canvas);

            for delta in self.canvas.delta() {
                self.writer.emit_move(delta.position());
                self.writer.emit_foreground(delta.cell().foreground());
                self.writer.emit_background(delta.cell().background());
                self.writer.emit_glyph(delta.cell().glyph());
            }

            if let Err(error) = self.output.write_all(self.writer.written()) {
                self.writer.forget();
                self.writer.clear();
                return Err(error.into());
            }

            self.writer.clear();
            self.canvas.clear_delta();

            match pace {
                Pace::Soon => {}
                Pace::At(deadline) => {
                    thread::sleep(deadline.saturating_duration_since(Instant::now()));
                }
                Pace::Event => thread::sleep(WAIT_POLL_INTERVAL),
                Pace::Stop => return Ok(()),
            }
        }
    }
}

impl<P> Drop for Terminal<P> {
    fn drop(&mut self) {
        let _ = self.output.write_all(Control::Reset.slice());
        let _ = self.output.write_all(Control::Alternate(false).slice());
        let _ = self.output.write_all(Control::Cursor(true).slice());
    }
}
