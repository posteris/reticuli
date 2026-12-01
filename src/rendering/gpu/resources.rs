use std::{mem::size_of, num::NonZeroU16};

use bytemuck::cast_slice;
use wgpu::util::DeviceExt;
use winit::dpi::PhysicalSize;

use crate::common::{cell::Cell, size::Size};

pub(super) const CELL_WIDTH_PX: u32 = 8;
pub(super) const CELL_HEIGHT_PX: u32 = 16;

#[inline]
pub(super) fn cells_bytes(size: Size) -> u64 {
    size.area() as u64 * size_of::<Cell>() as u64
}

#[inline]
fn dimension(pixels: u32, cell: u32) -> NonZeroU16 {
    let cells = (pixels / cell).clamp(1, u16::MAX as u32) as u16;
    NonZeroU16::new(cells).unwrap_or(NonZeroU16::MIN)
}

#[inline]
pub(super) fn grid_size(pixels: PhysicalSize<u32>) -> Size {
    Size::new(
        dimension(pixels.width, CELL_WIDTH_PX),
        dimension(pixels.height, CELL_HEIGHT_PX),
    )
}

#[inline]
fn grid_data(size: Size) -> [u32; 4] {
    [
        size.width() as u32,
        size.height() as u32,
        CELL_WIDTH_PX,
        CELL_HEIGHT_PX,
    ]
}

pub(super) fn create_cells_buffer(device: &wgpu::Device, size: Size) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: cells_bytes(size),
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

pub(super) fn create_grid_buffer(device: &wgpu::Device, size: Size) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents: cast_slice::<u32, u8>(&grid_data(size)),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    })
}

pub(super) fn write_grid(queue: &wgpu::Queue, buffer: &wgpu::Buffer, size: Size) {
    queue.write_buffer(buffer, 0, cast_slice::<u32, u8>(&grid_data(size)));
}

pub(super) fn create_bind_group(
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
                resource: wgpu::BindingResource::Buffer(cells_buffer.as_entire_buffer_binding()),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Buffer(grid_buffer.as_entire_buffer_binding()),
            },
        ],
    })
}

#[inline]
pub(super) unsafe fn cells_as_bytes(cells: &[Cell]) -> &[u8] {
    // SAFETY: The shared Cell is repr(C); Color and Glyph each occupy one u32
    // with no implicit padding, so Cell is three u32 words and matches the
    // shader's Cell. Every field bit pattern is valid, so this object
    // representation can be read as bytes.
    unsafe { std::slice::from_raw_parts(cells.as_ptr().cast::<u8>(), size_of_val(cells)) }
}
