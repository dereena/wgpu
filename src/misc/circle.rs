use bytemuck::{Pod,Zeroable};
use wgpu::*;
use crate::compute::body::Body;
use crate::storage::buffer::{create_buffer_organized};

#[derive(Copy, Clone, Pod, Zeroable, Debug)]
#[repr(C)]
pub struct Circle {
    pub position: [f32; 2],
    pub position_old: [f32; 2],
    pub radius: f32,
    pub color: [f32;4],
}

impl Default for Circle {
    fn default() -> Self {
        Self {
            radius: 1.0,
            position: [0.0, 0.0],
            position_old: [0.0, 0.0],
            color:[0.0,0.0,0.0,1.0],
        }
    }
}

fn to_circle(bodies:&Vec<Body>) -> Vec<Circle>{
    let mut circles:Vec<Circle> = Vec::new();
    for body in bodies {
        circles.push(Circle {
            position:body.position.to_array(),
            position_old:body.position.to_array(),
            radius:body.radius,
            color:body.color.to_array()
        })
    }
    circles
}


impl Circle {
    pub fn create_buffer(data:&Vec<Body>,device: &Device) -> Buffer {
        create_buffer_organized(&to_circle(data), BufferUsages::STORAGE | BufferUsages::COPY_DST, "Circle Buffer", device)
    }
}