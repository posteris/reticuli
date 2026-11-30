use std::mem::size_of;

use crate::common::{cell::Cell, color::Color, glyph::Glyph};

// Cell maps directly to the shader's three-u32 struct: two RGBA words and one
// word for the glyph (currently one byte plus explicit padding).
const _: () = {
    assert!(size_of::<Color>() == size_of::<u32>());
    assert!(size_of::<Glyph>() == size_of::<u32>());
    assert!(size_of::<Cell>() == size_of::<u32>() * 3);
};

#[inline]
pub(super) fn module(device: &wgpu::Device) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"))
}
