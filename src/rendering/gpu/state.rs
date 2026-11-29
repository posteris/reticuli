use std::sync::Arc;

use winit::{
    dpi::PhysicalSize,
    event_loop::ActiveEventLoop,
    window::{Window as WinitWindow, WindowAttributes},
};

use crate::common::size::Size;

use super::{
    Error,
    resources::{
        CELL_HEIGHT_PX, CELL_WIDTH_PX, create_bind_group, create_cells_buffer, grid_size,
        write_grid,
    },
    shader::SHADER,
};

pub(super) struct State {
    pub(super) window: Arc<WinitWindow>,
    pub(super) surface: wgpu::Surface<'static>,
    pub(super) device: wgpu::Device,
    pub(super) queue: wgpu::Queue,
    pub(super) config: wgpu::SurfaceConfiguration,
    pub(super) pipeline: wgpu::RenderPipeline,
    pub(super) bind_group: wgpu::BindGroup,
    pub(super) cells_buffer: wgpu::Buffer,
    pub(super) grid_buffer: wgpu::Buffer,
}

impl State {
    pub(super) fn new(event_loop: &ActiveEventLoop, size: Size) -> Result<(Self, Size), Error> {
        let window = Arc::new(
            event_loop.create_window(
                WindowAttributes::default()
                    .with_title("Reticuli")
                    .with_inner_size(PhysicalSize::new(
                        size.width() as u32 * CELL_WIDTH_PX,
                        size.height() as u32 * CELL_HEIGHT_PX,
                    )),
            )?,
        );

        // Avoid the GL backend: the AMD GL driver fast-fails while tearing down
        // a surface on window close. Prefer the native backends instead.
        let backends = wgpu::Backends::DX12 | wgpu::Backends::VULKAN | wgpu::Backends::METAL;
        let backends = backends & wgpu::Instance::enabled_backend_features();
        if backends.is_empty() {
            return Err(Error::Backend);
        }

        let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        descriptor.backends = backends;
        let instance = wgpu::Instance::new(descriptor);
        let adapter =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))?;

        let surface = instance.create_surface(window.clone())?;
        let window_size = window.inner_size();
        let size = grid_size(window_size);
        let caps = surface.get_capabilities(&adapter);

        // Cell colors are already sRGB bytes. A non-sRGB surface avoids encoding
        // them a second time, and Srgb keeps the expected color space.
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|format| !format.is_srgb())
            .ok_or(Error::Format)?;

        let mut config = surface
            .get_default_config(&adapter, window_size.width, window_size.height)
            .ok_or(Error::Config)?;
        config.format = format;
        config.color_space = wgpu::SurfaceColorSpace::Srgb;
        config.present_mode = wgpu::PresentMode::Fifo;

        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        surface.configure(&device, &config);

        let cells_buffer = create_cells_buffer(&device, size);
        let grid_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        write_grid(&queue, &grid_buffer, size);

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
            create_bind_group(&device, &bind_group_layout, &cells_buffer, &grid_buffer);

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

        if let Some(error) = pollster::block_on(scope.pop()) {
            return Err(error.into());
        }

        Ok((
            Self {
                window,
                surface,
                device,
                queue,
                config,
                pipeline,
                bind_group,
                cells_buffer,
                grid_buffer,
            },
            size,
        ))
    }
}
