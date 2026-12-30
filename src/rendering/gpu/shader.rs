use std::mem::size_of;

use crate::common::{cell::Cell, color::Color, glyph::Glyph};

const _: () = {
    assert!(size_of::<Color>() == 3);
    assert!(size_of::<Glyph>() == 1);
    assert!(size_of::<Cell>() == 8);
};

#[inline]
pub(super) fn module(device: &wgpu::Device) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"))
}
