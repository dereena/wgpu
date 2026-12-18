//use glm::*;
use wgpu::*;
use wgpu::util::{BufferInitDescriptor, DeviceExt};


pub struct Mesh {
    pub vertex_buffer: Buffer,
    pub index_buffer: Buffer,
}

#[derive(bytemuck::Pod,bytemuck::Zeroable,Copy, Clone,Default)]
#[repr(C)]
pub struct Vertex {
    position:[f32;3],
    color:[f32;3],
}

const VERTICES: &[Vertex] = &[
    Vertex { position: [2.0 * 0.0, 2.0, 0.0], color: [0.9, 0.3, 0.5] }, // A
    Vertex { position: [2.0 * 1.7321, -1.0, 0.0], color: [0.5, 0.0, 0.5] }, // B
    Vertex { position: [2.0 * -1.7321, -1.0, 0.0], color: [0.5, 0.0, 0.5] }, // C
];

pub const INDICES: &[u16] = &[0,1,2,3,4,5];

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
    let vertices_as_bytes:&[u8] = bytemuck::cast_slice(&VERTICES); // converting vertices into bytes
    let vertex_buffer_descriptor = BufferInitDescriptor { // buffer config
        label: Some("Triangle Vertex Buffer"),
        usage: BufferUsages::VERTEX, //serves as a buffer that contains triangle vertices
        contents: vertices_as_bytes,
    };
    let vertex_buffer = device.create_buffer_init(&vertex_buffer_descriptor); //creates the buffer already initialized

    let indices_as_bytes = bytemuck::cast_slice(&INDICES);
    let index_buffer_descriptor = BufferInitDescriptor { // buffer config
        label: Some("Triangle Index Buffer"),
        usage: BufferUsages::INDEX, //serves as a buffer that contains triangle indices
        contents: indices_as_bytes,
    };
    let index_buffer = device.create_buffer_init(&index_buffer_descriptor); //creates the buffer already initialized

    Mesh {
        vertex_buffer,
        index_buffer
    }
}

/*
var positions = array<vec2<f32>, 3>(
        vec2<f32>(-0.75, -0.75),
        vec2<f32>( 0.75, -0.75),
        vec2<f32>(  0.0,  0.75),
    );

    var colors = array<vec3<f32>, 3>(
        vec3<f32>(1.0, 0.0, 0.0),
        vec3<f32>(0.0, 1.0, 0.0),
        vec3<f32>(0.0, 0.0, 1.0),
    );

 */