use super::{Result, platform::Platform, sequence::Control, writer::Writer};
use crate::{
    common::grid::Grid,
    rendering::{pace::Pace, painter::Painter},
};
use std::{
    fs::File,
    io::Write,
    thread,
    time::{Duration, Instant},
};

pub struct Terminal<P> {
    painter: P,
    current: Grid,
    previous: Grid,
    writer: Writer,
    output: File,
}

impl<P> Drop for Terminal<P> {
    fn drop(&mut self) {
        let _ = self.output.write_all(Control::Reset.slice());
        let _ = self.output.write_all(Control::Alternate(false).slice());
        let _ = self.output.write_all(Control::Cursor(true).slice());
    }
}

impl<P: Painter> Terminal<P> {
    #[inline]
    pub fn new(painter: P) -> Result<Self> {
        let mut output = Platform::get_terminal_file()?;
        let size = Platform::get_terminal_size(&output)?;

        let current = Grid::new(size);
        let previous = Grid::new(size);
        let writer = Writer::new(size);

        output.write_all(Control::Cursor(false).slice())?;
        output.write_all(Control::Alternate(true).slice())?;
        output.write_all(Control::Clear.slice())?;

        Ok(Self {
            painter,
            current,
            previous,
            writer,
            output,
        })
    }

    #[inline]
    pub fn run(mut self) -> Result<()> {
        const WAIT_POLL_INTERVAL: Duration = Duration::from_millis(50);

        loop {
            let size = Platform::get_terminal_size(&self.output)?;
            if self.current.size() != size {
                self.current.resize(size);
                self.previous.resize(size);
                self.writer.resize(size);
            }

            let pace = self.painter.paint(&mut self.current);

            for (position, cell) in self.current.diff(&self.previous) {
                self.writer.emit_move(position);
                self.writer.emit_foreground(cell.foreground());
                self.writer.emit_background(cell.background());
                self.writer.emit_glyph(cell.glyph());
            }

            if let Err(error) = self.output.write_all(self.writer.written()) {
                self.writer.forget();
                self.writer.clear();
                return Err(error.into());
            }

            self.writer.clear();
            self.previous
                .cells_mut()
                .copy_from_slice(self.current.cells());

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
