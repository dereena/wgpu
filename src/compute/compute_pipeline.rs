use wgpu::*;

pub struct ComputePipelineBuilder<'a> {
    bind_group_layouts: Vec<Option<&'a BindGroupLayout>>,
    device: &'a Device
}

impl <'a> ComputePipelineBuilder <'a> {
    pub fn new(device:&'a Device) -> Self {
        ComputePipelineBuilder {
            bind_group_layouts: Vec::new(),
            device,
        }
    }


    pub fn add_bind_group_layout(&mut self, layout: Option<&'a BindGroupLayout>) {
        self.bind_group_layouts.push(layout);
    }

    pub fn add_bind_group_layouts(&mut self, layouts: &'a[Option<&'a BindGroupLayout>]) {
        for layout in layouts {
            self.bind_group_layouts.push(*layout);
        }
    }

    pub fn build(&self,label:&str, entry_point: Option<&str>) -> ComputePipeline {
        let shader_module = self.device.create_shader_module(include_wgsl!("../shaders/compute.wgsl"));

        let pipeline_layout = self.device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &self.bind_group_layouts,
            immediate_size: 0,
        });


        let pipeline = self.device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some(label),
            layout: Some(&pipeline_layout),
            module: &shader_module,
            entry_point,
            compilation_options: Default::default(),
            cache: Default::default(),
        });

        pipeline
    }
}