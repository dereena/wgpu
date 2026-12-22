use glam::{Vec2,Vec4};
use bytemuck::{Pod,Zeroable};
use wgpu::{Buffer, BufferUsages, Device};
use crate::storage::buffer::create_buffer_organized;
use crate::starting_data::starting_data::starting_data;

#[derive(Debug)]
pub struct BodyBuffers {
    pub position_buffer:Buffer,
    pub velocity_buffer:Buffer,
    pub acceleration_buffer:Buffer,
    pub color_buffer:Buffer,
    pub mass_buffer:Buffer,
    pub radius_buffer:Buffer,

}

#[derive(Clone, PartialEq, Copy)]
pub struct Body {
    pub position:Vec2,
    pub velocity:Vec2,
    pub acceleration:Vec2,
    pub color:Vec4,
    pub mass:f32,
    pub radius:f32,
}
impl BodyBuffers {
    pub fn new(star_count:usize,device: &Device) -> (Vec<Body>,Self) {
        let mut position: Vec<[f32; 2]> = Vec::new();
        let mut velocity: Vec<[f32; 2]> = Vec::new();
        let mut acceleration: Vec<[f32; 2]> = Vec::new();
        let mut mass: Vec<f32> = Vec::new();
        let mut radius: Vec<f32> = Vec::new();
        let mut color: Vec<[f32;4]> = Vec::new();

        let bodies = starting_data(star_count);

        for body in bodies.clone() {
            position.push(body.position.to_array());
            velocity.push(body.velocity.to_array());
            acceleration.push(body.acceleration.to_array());
            color.push(body.color.to_array());
            mass.push(body.mass);
            radius.push(body.radius);
        }
        let position_buffer = create_body_buffer(&position, "Position Buffer", device);
        let velocity_buffer = create_body_buffer(&velocity, "Velocity Buffer", device);
        let acceleration_buffer = create_body_buffer(&acceleration, "Acceleration Buffer", device);
        let color_buffer = create_body_buffer(&color, "color Buffer", device);
        let mass_buffer = create_body_buffer(&mass, "Mass Buffer", device);
        let radius_buffer = create_body_buffer(&radius, "Radius Buffer", device);
        (bodies,BodyBuffers {
            position_buffer,
            velocity_buffer,
            acceleration_buffer,
            color_buffer,
            mass_buffer,
            radius_buffer,
        })
    }
}

fn create_body_buffer<U: Pod + Zeroable>(organized_data:&[U],label: &str,device:&Device) -> Buffer {
    create_buffer_organized(organized_data, BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,label,device)
}















