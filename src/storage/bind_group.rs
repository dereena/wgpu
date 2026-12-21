use wgpu::*;
use crate::compute::body::BodyBuffers;

#[derive(Debug)]
pub struct BindGroups {
    pub render_bind_group: BindGroup,
    pub compute_bind_group: BindGroup,
}


pub struct BindGroupBuilder <'a> {
    entries: Vec<BindGroupEntry<'a>>,
    layout: Option<&'a BindGroupLayout>,
    device: &'a Device,
}

impl <'a> BindGroupBuilder <'a> {
    pub fn new(device:&'a Device) -> Self {
        BindGroupBuilder {
            entries: Vec::new(),
            layout: None,
            device,
        }
    }

    pub fn reset(&mut self) {
        self.entries.clear();
    }

    pub fn set_layout(&mut self, layout:&'a BindGroupLayout, layouts:&mut Vec<Option<&'a BindGroupLayout>>) {
        self.layout = Some(layout);
        layouts.push(Some(layout));
    }

    pub fn add_material_buffer(&mut self, view: &'a TextureView, sampler: &'a Sampler) {
        self.entries.push(BindGroupEntry { //texture bind group
            binding: self.entries.len() as u32,
            resource: BindingResource::TextureView(view)
        });
        self.entries.push(BindGroupEntry { //sampler bind group
            binding: self.entries.len() as u32,
            resource:  BindingResource::Sampler(sampler)
        });
    }

    pub fn add_buffer(&mut self,buffer:&'a Buffer) {
        self.entries.push(BindGroupEntry {
            binding: self.entries.len() as u32,
            resource: buffer.as_entire_binding(),
        })
    }
    
    pub fn add_body_buffers(&mut self, body_buffers:&'a BodyBuffers) {
        self.add_buffer(&body_buffers.position_buffer);
        self.add_buffer(&body_buffers.velocity_buffer);
        self.add_buffer(&body_buffers.acceleration_buffer);
        self.add_buffer(&body_buffers.color_buffer);
        self.add_buffer(&body_buffers.mass_buffer);
        self.add_buffer(&body_buffers.radius_buffer);
    }

    pub fn build_bind_group(&mut self,label: &str) -> BindGroup {
        let bind_group_descriptor = BindGroupDescriptor {
            entries: &self.entries,
            layout:self.layout.unwrap(),
            label:Some(label),
        };
        println!("{:?} (group): {:?}", label, self.entries.len());
        let bind_group = self.device.create_bind_group(&bind_group_descriptor);
        self.reset();
        bind_group
    }
}