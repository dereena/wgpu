use bytemuck::*;
use glfw::Window;
use wgpu::*;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use crate::render::mesh::Vertex;

#[derive(Zeroable, Pod, Copy, Clone, Debug, Default)]
#[repr(C)]
pub struct GpuUniform {
    pub aspect_ratio:f32,
}

impl GpuUniform {
    pub fn new() -> GpuUniform {
        GpuUniform::default()
    }

    pub fn update_aspect_ratio(&mut self, size:&(i32,i32)) {
        self.aspect_ratio = size.0 as f32/ size.1 as f32;
    }

    pub fn make_data_buffer(&self, device:&Device) -> Buffer {
        let organized_data = &[*self];
        let data_as_bytes = cast_slice(organized_data);
        let buffer_descriptor = BufferInitDescriptor {
            label: Some("Gpu Data Buffer"),
            contents:data_as_bytes,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        };
        let data_buffer = device.create_buffer_init(&buffer_descriptor);
        data_buffer
    }
}