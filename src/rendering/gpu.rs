use std::{mem::size_of, sync::Arc, time::Instant};

use bytemuck::cast_slice;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    error::EventLoopError,
    event::{StartCause, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window as WinitWindow, WindowAttributes},
};

use crate::{
    common::{cell::Cell, color::Color, glyph::Glyph, size::Size},
    rendering::{canvas::Canvas, pace::Pace, painter::Painter},
};

const CELL_WIDTH_PX: u32 = 8;
const CELL_HEIGHT_PX: u32 = 16;

// Cell maps directly to the shader's three-u32 struct: two RGBA words and one
// word for the glyph (currently one byte plus explicit padding).
const _: () = {
    assert!(size_of::<Color>() == size_of::<u32>());
    assert!(size_of::<Glyph>() == size_of::<u32>());
    assert!(size_of::<Cell>() == size_of::<u32>() * 3);
};

const SHADER: &str = r#"
struct VertexOut {
    @builtin(position) position: vec4f,
};

struct GpuCell {
    foreground: u32,
    background: u32,
    glyph: u32,
};

struct Grid {
    size: vec2u,
    cell_size: vec2u,
};

@group(0) @binding(0) var<storage, read> cells: array<GpuCell>;
@group(0) @binding(1) var<uniform> grid: Grid;

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOut {
    let corners = array<vec2f, 3>(
        vec2f(-1.0, -1.0),
        vec2f( 3.0, -1.0),
        vec2f(-1.0,  3.0),
    );

    let p = corners[index];

    var out: VertexOut;
    out.position = vec4f(p, 0.0, 1.0);
    return out;
}

@fragment
fn fs_main(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let coord = vec2u(floor(position.xy / vec2f(grid.cell_size)));

    if (coord.x >= grid.size.x || coord.y >= grid.size.y) {
        return vec4f(0.0, 0.0, 0.0, 1.0);
    }

    let index = coord.y * grid.size.x + coord.x;

    return unpack4x8unorm(cells[index].background);
}
"#;

pub struct Window {
    canvas: Canvas,
    state: Option<State>,
    next_paint: Option<Instant>,
}

struct State {
    window: Arc<WinitWindow>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    cells_buffer: wgpu::Buffer,
    grid_buffer: wgpu::Buffer,
}

impl Window {
    #[inline]
    pub fn new(size: Size) -> Self {
        let size = Size::new(size.width().max(1), size.height().max(1));

        Self {
            canvas: Canvas::new(size),
            state: None,
            next_paint: None,
        }
    }

    pub fn run(&mut self, painter: &mut impl Painter) -> Result<(), EventLoopError> {
        let event_loop = EventLoop::new()?;
        let mut app = App {
            backend: self,
            painter,
        };
        event_loop.run_app(&mut app)
    }

    #[inline]
    fn request_redraw(&self) {
        if let Some(state) = &self.state {
            state.window.request_redraw();
        }
    }

    fn resume(&mut self, event_loop: &ActiveEventLoop) {
        let size = self.canvas.size();
        let window = Arc::new(
            event_loop
                .create_window(
                    WindowAttributes::default()
                        .with_title("Reticuli")
                        .with_inner_size(PhysicalSize::new(
                            size.width() as u32 * CELL_WIDTH_PX,
                            size.height() as u32 * CELL_HEIGHT_PX,
                        )),
                )
                .expect("failed to create window"),
        );

        let instance = wgpu::Instance::default();
        let adapter =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
                .expect("no suitable GPU adapter");
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .expect("failed to request device");

        let surface = instance
            .create_surface(window.clone())
            .expect("failed to create surface");
        let window_size = window.inner_size();
        let caps = surface.get_capabilities(&adapter);

        // Cell colors are already sRGB bytes. A non-sRGB surface avoids encoding
        // them a second time, and Srgb keeps the expected color space.
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|format| !format.is_srgb())
            .expect("no non-sRGB surface format available");

        let mut config = surface
            .get_default_config(&adapter, window_size.width, window_size.height)
            .expect("surface is not supported by this adapter");
        config.format = format;
        config.color_space = wgpu::SurfaceColorSpace::Srgb;
        config.present_mode = wgpu::PresentMode::Fifo;
        surface.configure(&device, &config);

        let cells_buffer = Self::create_cells_buffer(&device, size);
        let grid_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self::write_grid(&queue, &grid_buffer, size);

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let bind_group =
            Self::create_bind_group(&device, &bind_group_layout, &cells_buffer, &grid_buffer);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        self.state = Some(State {
            window,
            surface,
            device,
            queue,
            config,
            pipeline,
            bind_group,
            cells_buffer,
            grid_buffer,
        });
        self.next_paint = None;

        self.request_redraw();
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

                    Self::write_grid(&state.queue, &state.grid_buffer, size);
                    state.cells_buffer = Self::create_cells_buffer(&state.device, size);

                    let layout = state.pipeline.get_bind_group_layout(0);
                    state.bind_group = Self::create_bind_group(
                        &state.device,
                        &layout,
                        &state.cells_buffer,
                        &state.grid_buffer,
                    );
                }

                self.request_redraw();
            }

            WindowEvent::RedrawRequested => self.render(painter),

            _ => {}
        }
    }

    fn render(&mut self, painter: &mut impl Painter) {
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
            wgpu::CurrentSurfaceTexture::Outdated => {
                state.surface.configure(&state.device, &state.config);
                self.request_redraw();
                return;
            }
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Lost
            | wgpu::CurrentSurfaceTexture::Validation => return,
        };

        let redraw_now = match painter.paint(&mut self.canvas) {
            Pace::Next => {
                self.next_paint = None;
                true
            }
            Pace::At(deadline) => {
                self.next_paint = Some(deadline);
                false
            }
            Pace::Wait => {
                self.next_paint = None;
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

    fn create_cells_buffer(device: &wgpu::Device, size: Size) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: size.area() as u64 * size_of::<Cell>() as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn write_grid(queue: &wgpu::Queue, buffer: &wgpu::Buffer, size: Size) {
        queue.write_buffer(
            buffer,
            0,
            cast_slice::<u32, u8>(&[
                size.width() as u32,
                size.height() as u32,
                CELL_WIDTH_PX,
                CELL_HEIGHT_PX,
            ]),
        );
    }

    fn create_bind_group(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        cells_buffer: &wgpu::Buffer,
        grid_buffer: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(
                        cells_buffer.as_entire_buffer_binding(),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Buffer(grid_buffer.as_entire_buffer_binding()),
                },
            ],
        })
    }
}

struct App<'a, P: Painter> {
    backend: &'a mut Window,
    painter: &'a mut P,
}

impl<P: Painter> ApplicationHandler for App<'_, P> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.backend.resume(event_loop);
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

#[inline]
unsafe fn cells_as_bytes(cells: &[Cell]) -> &[u8] {
    // SAFETY: Cell is repr(C), Color and Glyph occupy exactly one u32 each with
    // no implicit padding, and the assertion above matches Cell's stride to the
    // shader's three-u32 struct. Every field bit pattern is valid, so the byte
    // view is sound.
    unsafe { std::slice::from_raw_parts(cells.as_ptr().cast::<u8>(), size_of_val(cells)) }
}

fn grid_size(pixels: PhysicalSize<u32>) -> Size {
    Size::new(
        (pixels.width / CELL_WIDTH_PX).clamp(1, u16::MAX as u32) as u16,
        (pixels.height / CELL_HEIGHT_PX).clamp(1, u16::MAX as u32) as u16,
    )
}
