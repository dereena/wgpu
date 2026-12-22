#![allow(non_snake_case)]
use bytemuck::{Pod, Zeroable};
use wgpu::{Device, Buffer, BufferUsages};
use crate::consts;
use crate::consts::RADIUS;
use crate::storage::buffer::*;
use crate::interface::camera::CameraRaw;


#[derive(Copy, Clone, Debug, Default, Pod, Zeroable)]
#[repr(C)]
pub struct GPUUniform {
    pub constants: Constants,
    pub camera:CameraRaw,
    pub aspect_ratio:f32,
    pub accumulated_dt:f32,
    pub dt:f32,
    pub radius:f32,
}

impl GPUUniform {
    pub fn new() -> Self {
        Self {
            radius:RADIUS,
            ..Default::default()
        }
    }

    pub fn update_aspect_ratio(&mut self, size:&(i32,i32)) {
        self.aspect_ratio = size.0 as f32/ size.1 as f32;
    }
    pub fn make_data_buffer(&self, device:&Device) -> Buffer {
        let data_buffer = create_buffer_unorganized(self, BufferUsages::UNIFORM | BufferUsages::COPY_DST, "GPU Uniform Buffer", device);
        data_buffer
    }
}

#[derive(Copy, Clone, Debug, Pod, Zeroable)]
#[repr(C)]
pub struct Constants {
    GRAVITY:f32,
    AU:f32,
    EPSILON:f32,
    M_SUN:f32,
    WORKGROUP_SIZE:u32,
    _thing:u32,
    _thing_1:u32,
    _thing_2:u32,
}

impl Default for Constants {
    fn default() -> Self {
        Self {
            GRAVITY:consts::GRAVITY,
            AU:consts::AU,
            EPSILON:consts::EPSILON,
            M_SUN:consts::M_SUN,
            WORKGROUP_SIZE:consts::WORKGROUP_SIZE,
            _thing:0,
            _thing_1:0,
            _thing_2:0,
        }
    }
}
