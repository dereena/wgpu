use wgpu::*;

#[derive(Debug)]
pub struct BindGroupLayouts {
    pub render_bind_group_layout:BindGroupLayout,
    pub compute_bind_group_layout:BindGroupLayout,
}

pub struct LayoutBuilder <'a> {
    entries:Vec<BindGroupLayoutEntry>,
    device: &'a Device,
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
        self.entries.push(BindGroupLayoutEntry { //texture bind group
            binding: self.entries.len() as u32,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture {
                multisampled: false,
                view_dimension: TextureViewDimension::D2,
                sample_type: TextureSampleType::Float { filterable: true },
            },
            count: None,
        });
        self.entries.push(BindGroupLayoutEntry { //sampler bind group
            binding: self.entries.len() as u32,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Sampler(SamplerBindingType::Filtering), //filtering lerps between colors at noninteger coordinates
            count: None,
        });
    }
    
    

    pub fn add_compute(&mut self,read_only:bool) {
        self.add_entry(ShaderStages::COMPUTE,BufferBindingType::Storage { read_only })
    }

    pub fn add_computes(&mut self,read_only:bool, num:usize) {
        for _ in 0..num {
            self.add_entry(ShaderStages::COMPUTE, BufferBindingType::Storage { read_only })
        }
    }

    pub fn add_uniform(&mut self) {
        self.add_entry(ShaderStages::COMPUTE | ShaderStages::VERTEX_FRAGMENT, BufferBindingType::Uniform);
    }

    pub fn add_entry(&mut self, shader_stages:ShaderStages, buffer_type:BufferBindingType) {
        self.entries.push(BindGroupLayoutEntry {
            binding: self.entries.len() as u32,
            visibility: shader_stages,
            ty: BindingType::Buffer {
                ty: buffer_type,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        })
    }


    
    pub fn build_layout(&mut self,label: &str) -> BindGroupLayout {
        let layout_descriptor = BindGroupLayoutDescriptor {
            entries: &self.entries,
            label:Some(label),
        };
        println!("{:?} (layout): {:?}", label, self.entries.len());
        let bind_group_layout = self.device.create_bind_group_layout(&layout_descriptor);
        self.reset();
        bind_group_layout
    }
}