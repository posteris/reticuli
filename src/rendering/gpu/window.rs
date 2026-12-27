use winit::{
    application::ApplicationHandler,
    event::{StartCause, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
};

use crate::{
    common::{grid::Grid, size::Size},
    rendering::{pace::Pace, painter::Painter},
};

use super::{
    Error,
    resources::{
        cells_as_bytes, cells_bytes, create_bind_group, create_cells_buffer, grid_size, write_grid,
    },
    state::State,
};

pub struct Window<P> {
    painter: P,
    frame: Grid,
    state: Option<State>,
    // winit callbacks cannot return errors, so setup failures are held here and
    // returned by Window::run once the event loop exits.
    error: Option<Error>,
}

impl<P: Painter> Window<P> {
    #[inline]
    pub fn new(painter: P, size: Size) -> Self {
        let frame = Grid::new(size);
        let state = None;
        let error = None;

        Self {
            painter,
            frame,
            state,
            error,
        }
    }

    pub fn run(mut self) -> Result<(), Error> {
        let event_loop = EventLoop::new()?;
        event_loop.run_app(&mut self)?;

        match self.error {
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
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),

            WindowEvent::Resized(pixels) => {
                let size = grid_size(pixels);
                self.frame.resize(size);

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

            WindowEvent::RedrawRequested => self.render(event_loop),

            _ => {}
        }
    }

    fn render(&mut self, event_loop: &ActiveEventLoop) {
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

        match self.painter.paint(&mut self.frame) {
            Pace::Soon => self.request_redraw(),
            Pace::At(deadline) => {
                event_loop.set_control_flow(ControlFlow::WaitUntil(deadline));
            }
            Pace::Event => event_loop.set_control_flow(ControlFlow::Wait),
            Pace::Stop => event_loop.exit(),
        }

        state.queue.write_buffer(&state.cells_buffer, 0, unsafe {
            cells_as_bytes(self.frame.cells())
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
    }
}

impl<P: Painter> ApplicationHandler for Window<P> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        match State::new(event_loop, self.frame.size()) {
            Ok((state, size)) => {
                self.frame.resize(size);
                self.state = Some(state);
                self.request_redraw();
            }
            Err(error) => {
                self.error = Some(error);
                event_loop.exit();
            }
        }
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. }) {
            self.request_redraw();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        self.handle_event(event_loop, window_id, event);
    }
}
