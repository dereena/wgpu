use wgpu::*;
use std::fs;

pub struct Material {
    pub bind_group: BindGroup,
}

impl Material {
    pub fn new(filename: &'static str,) {
        fs::read_to_string(filename).unwrap();
        
    }
}