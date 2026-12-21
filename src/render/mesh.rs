use bytemuck::{Pod, Zeroable};
//use glm::*;
use bytemuck;
use wgpu::*;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use crate::storage::buffer::{create_buffer_organized};


pub struct Mesh {
    pub vertex_buffer: Buffer,
    pub index_buffer: Buffer,
}

#[derive(Copy, Clone, Debug, Default, Pod, Zeroable)]
#[repr(C)]
pub struct Vertex {
    position:[f32;3],
    color:[f32;4],
}

const VERTICES: &[Vertex] = &[ // these are the coordinates of a triangle that perfectly encompasses a sphere of radius 1
    Vertex { position: [0.0, 2.0, 0.0], color: [0.0,0.0,0.0,0.0] }, // A
    Vertex { position: [1.7321, -1.0, 0.0], color: [0.0,0.0,0.0,0.0] }, // B
    Vertex { position: [-1.7321, -1.0, 0.0], color: [0.0,0.0,0.0,0.0] }, // C
];

pub const INDICES: &[u16] = &[0,1,2];

impl Vertex {
    pub fn get_layout() -> Option<VertexBufferLayout<'static>> {
        const ATTRIBUTES: [VertexAttribute; 2] = vertex_attr_array![0 => Float32x3, 1 => Float32x3];
        Some(VertexBufferLayout {
            array_stride: size_of::<Vertex>() as BufferAddress,
            step_mode: VertexStepMode::Vertex,
            attributes: &ATTRIBUTES
        })
    }
}

pub fn make_triangle_mesh(device:&Device) -> Mesh {
    let vertex_buffer = create_buffer_organized(&VERTICES, BufferUsages::VERTEX, "Triangle Vertex Buffer", device);

    let indices_as_bytes = bytemuck::cast_slice(&INDICES);
    let index_buffer_descriptor = BufferInitDescriptor { // buffer config
        label: Some("Triangle Index Buffer"),
        usage: BufferUsages::INDEX, //serves as a buffer that contains triangle indices
        contents: &indices_as_bytes,
    };
    let index_buffer = device.create_buffer_init(&index_buffer_descriptor); //creates the buffer already initialized

    Mesh {
        vertex_buffer,
        index_buffer
    }
}