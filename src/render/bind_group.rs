use wgpu::*;

pub struct LayoutBuilder <'a> {
    entries:Vec<wgpu::BindGroupLayoutEntry>,
    device: &'a wgpu::Device,
}

impl <'a> LayoutBuilder <'a> {
    pub fn new(device:&'a Device) -> Self {
        LayoutBuilder {
            entries:Vec::new(),
            device,
        }
    }

    pub fn reset(&mut self) {
        self.entries.clear();
    }

    pub fn add_material(&mut self) {
        self.entries.push(wgpu::BindGroupLayoutEntry { //texture bind group
            binding: self.entries.len() as u32,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                multisampled: false,
                view_dimension: wgpu::TextureViewDimension::D2,
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
            },
            count: None,
        });
        self.entries.push(wgpu::BindGroupLayoutEntry { //sampler bind group
            binding: self.entries.len() as u32,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), //filtering lerps between colors at non-indeger coordinates
            count: None,
        });
    }

    pub fn build_layout(&mut self,label: &str) -> BindGroupLayout {
        let layout_descriptor = BindGroupLayoutDescriptor {
            entries: &self.entries,
            label:Some(label),
        };
        let bind_group_layout = self.device.create_bind_group_layout(&layout_descriptor);
        self.reset();
        bind_group_layout
    }
}


/*
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }
            ],
            label: Some("Gpu Data Bind Group Layout"),*/