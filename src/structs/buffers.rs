use wgpu::{Buffer, BindGroup};

#[derive(Debug)]
pub struct Buffers {
    pub gpu_uniform_buffer:Buffer,
    pub vertex_buffer:Buffer,
    pub index_buffer:Buffer,
}

#[derive(Debug)]
pub struct BindGroups {
    pub gpu_uniform_bind_group: BindGroup
}