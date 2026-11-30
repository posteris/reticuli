use std::time::Instant;

use winit::{
    application::ApplicationHandler,
    event::{StartCause, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
};

use crate::{
    common::size::Size,
    rendering::{canvas::Canvas, pace::Pace, painter::Painter},
};

use super::{
    Error,
    resources::{
        cells_as_bytes, cells_bytes, create_bind_group, create_cells_buffer, grid_size, write_grid,
    },
    state::State,
};

pub struct Window {
    canvas: Canvas,
    state: Option<State>,
    next_paint: Option<Instant>,
}

struct App<'a, P: Painter> {
    backend: &'a mut Window,
    painter: &'a mut P,
    // winit callbacks cannot return errors, so setup failures are held here and
    // returned by Window::run once the event loop exits.
    error: Option<Error>,
}

impl Window {
    #[inline]
    pub fn new(size: Size) -> Self {
        let size = size.max(Size::MIN);

        Self {
            canvas: Canvas::new(size),
            state: None,
            next_paint: None,
        }
    }

    pub fn run(&mut self, painter: &mut impl Painter) -> Result<(), Error> {
        let event_loop = EventLoop::new()?;
        let mut app = App {
            backend: self,
            painter,
            error: None,
        };

        event_loop.run_app(&mut app)?;

        match app.error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    #[inline]
    fn request_redraw(&self) {
        if let Some(state) = &self.state {
            state.window.request_redraw();
        }
    }

    fn handle_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
        painter: &mut impl Painter,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),

            WindowEvent::Resized(pixels) => {
                let size = grid_size(pixels);
                self.canvas.resize(size);

                if let Some(state) = &mut self.state
                    && pixels.width > 0
                    && pixels.height > 0
                {
                    state.config.width = pixels.width;
                    state.config.height = pixels.height;
                    state.surface.configure(&state.device, &state.config);

                    write_grid(&state.queue, &state.grid_buffer, size);

                    if state.cells_buffer.size() < cells_bytes(size) {
                        state.cells_buffer = create_cells_buffer(&state.device, size);

                        let layout = state.pipeline.get_bind_group_layout(0);
                        state.bind_group = create_bind_group(
                            &state.device,
                            &layout,
                            &state.cells_buffer,
                            &state.grid_buffer,
                        );
                    }
                }

                self.request_redraw();
            }

            WindowEvent::RedrawRequested => self.render(event_loop, painter),

            _ => {}
        }
    }

    fn render(&mut self, event_loop: &ActiveEventLoop, painter: &mut impl Painter) {
        let Some(state) = self.state.as_ref() else {
            return;
        };

        // Acquire first. With Fifo this blocks until the presentation queue has
        // room, which paces CPU work before the painter runs.
        let mut reconfigure = false;
        let texture = match state.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) => texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(texture) => {
                reconfigure = true;
                texture
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                state.surface.configure(&state.device, &state.config);
                self.request_redraw();
                return;
            }
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => {
                self.request_redraw();
                return;
            }
        };

        let redraw_now = match painter.paint(&mut self.canvas) {
            Pace::Soon => {
                self.next_paint = None;
                true
            }
            Pace::At(deadline) => {
                self.next_paint = Some(deadline);
                false
            }
            Pace::Event => {
                self.next_paint = None;
                false
            }
            Pace::Stop => {
                self.next_paint = None;
                event_loop.exit();
                false
            }
        };

        state.queue.write_buffer(&state.cells_buffer, 0, unsafe {
            cells_as_bytes(self.canvas.cells())
        });

        let view = texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = state
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });

            pass.set_pipeline(&state.pipeline);
            pass.set_bind_group(0, &state.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        state.queue.submit(Some(encoder.finish()));
        state.queue.present(texture);

        if reconfigure {
            state.surface.configure(&state.device, &state.config);
        }

        self.canvas.clear_delta();

        if redraw_now {
            self.request_redraw();
        }
    }
}

impl<P: Painter> ApplicationHandler for App<'_, P> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        match State::new(event_loop, self.backend.canvas.size()) {
            Ok((state, size)) => {
                self.backend.canvas.resize(size);
                self.backend.state = Some(state);
                self.backend.request_redraw();
            }
            Err(error) => {
                self.error = Some(error);
                event_loop.exit();
            }
        }
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. })
            && self.backend.next_paint.is_some()
        {
            self.backend.request_redraw();
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        match self.backend.next_paint {
            Some(deadline) => event_loop.set_control_flow(ControlFlow::WaitUntil(deadline)),
            None => event_loop.set_control_flow(ControlFlow::Wait),
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        self.backend
            .handle_event(event_loop, window_id, event, self.painter);
    }
}
