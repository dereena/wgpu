use bytemuck::{Pod, Zeroable};
use wgpu::{Buffer, BufferDescriptor, BufferUsages, Device, MapMode, PollType};
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use crate::compute::body::BodyBuffers;

#[derive(Debug)]
pub struct RenderBuffers {
    pub gpu_uniform_buffer:Buffer,
    pub vertex_buffer:Buffer,
    pub index_buffer:Buffer,
}

#[derive(Debug)]
pub struct ComputeBuffers {
    pub body_buffers: BodyBuffers,
    pub circle_buffer: Buffer,
    pub output_buffer: Buffer,
}


pub fn create_buffer_empty(size:u64,usage:BufferUsages, label:&str, device:&Device) -> Buffer {
    let buffer_descriptor = BufferDescriptor {
        label: Some(label),
        size,
        usage,
        mapped_at_creation: false,
    };
    device.create_buffer(&buffer_descriptor)
}


pub fn create_buffer_unorganized<T: Pod + Zeroable>(data:&T,usage:BufferUsages,label: &str,device:&Device) -> Buffer {
    let organized_data = std::slice::from_ref(data);
    create_buffer_organized(organized_data,usage,label,device)
}


pub fn create_buffer_organized<U: Pod + Zeroable>(organized_data:&[U],usage:BufferUsages,label: &str,device:&Device) -> Buffer {
    let data_as_bytes = bytemuck::cast_slice(&organized_data);
    create_buffer_sliced(&data_as_bytes,usage,label,device)
}

pub fn create_buffer_sliced(data_as_bytes:&[u8],usage:BufferUsages,label: &str,device:&Device) -> Buffer {
    let buffer_descriptor = BufferInitDescriptor {
        label:Some(label),
        contents:data_as_bytes,
        usage,
    };
    device.create_buffer_init(&buffer_descriptor)
}

pub fn get_data(temp_buffer:&mut Buffer, device: &Device) -> Vec<u8> { //this was not written by me it's from the tutorial i dont understand it
    let (tx, rx) = std::sync::mpsc::channel();
    // The mapping process is async, so we'll need to create a channel to get
    // the success flag for our mapping


    // Release the mapped view before unmapping.
    temp_buffer.map_async(
        MapMode::Read,
        ..,
        move |result| {
            // Don't panic inside the callback if the receiver has closed.
            let _ = tx.send(result);
        },
    );

    // Drive GPU work and wait for the mapping callback.
    device.poll(PollType::Wait { submission_index: None, timeout: None }).unwrap();

    // Wait for the callback and check whether mapping succeeded.
    rx.recv().unwrap().unwrap();

    // The buffer is now mapped and can be read.
    let output_data = temp_buffer.get_mapped_range(..).unwrap().to_vec();
    temp_buffer.unmap();
    output_data
}

