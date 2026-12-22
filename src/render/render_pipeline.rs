use wgpu::*;

pub struct RenderPipelineBuilder<'a> { //builds the Pipeline, which passes starting_data to the gpu
    vertex_entry: String,
    fragment_entry: String,
    pixel_format: TextureFormat,
    vertex_buffer_layouts: Vec<Option<VertexBufferLayout<'a>>>,
    bind_group_layouts: Vec<Option<&'a BindGroupLayout>>,
    device: &'a Device

}

impl<'a> RenderPipelineBuilder <'a> {
    pub fn new(device:&'a Device) -> Self { // default values for Pipeline Builder, to be truly set later
        RenderPipelineBuilder {
            vertex_entry: "vs_main".to_string(),
            fragment_entry: "fs_main".to_string(),
            pixel_format: TextureFormat::Rgba8Unorm,
            vertex_buffer_layouts: Vec::new(),
            bind_group_layouts: Vec::new(),
            device,

        }
    }

    pub fn set_shader_module(&mut self, vertex_entry: &str, fragment_entry: &str) {
        self.vertex_entry = vertex_entry.to_string();
        self.fragment_entry = fragment_entry.to_string();
    }

    pub fn set_pixel_format(&mut self, pixel_format: TextureFormat) {
        self.pixel_format = pixel_format;
    }

    pub fn add_vertex_buffer_layout(&mut self, layout: Option<VertexBufferLayout<'a>>) {
        self.vertex_buffer_layouts.push(layout);
    }

    pub fn add_bind_group_layout(&mut self, layout: Option<&'a BindGroupLayout>) {
        self.bind_group_layouts.push(layout);
    }

    pub fn add_bind_group_layouts(&mut self, layouts: &'a[Option<&'a BindGroupLayout>]) {
        for layout in layouts {
        self.bind_group_layouts.push(*layout);
        }
    }

    pub fn reset(&mut self) {
        self.vertex_buffer_layouts.clear();
        self.bind_group_layouts.clear();
    }

    pub async fn build(&mut self, label:&str) -> RenderPipeline { //bind_group_layouts: & [Option<&BindGroupLayout>]
        let shader_module = self.device.create_shader_module(include_wgsl!("../shaders/render.wgsl"));

        let pipeline_layout_descriptor = PipelineLayoutDescriptor { // describe the structure of the starting_data (location, size, etc)
            label: Some(label),
            bind_group_layouts: &self.bind_group_layouts,
            immediate_size: 0,
        }; //crazy that we have config for our config
        //oh how naïve i was
        let pipeline_layout = self.device.create_pipeline_layout(&pipeline_layout_descriptor);

        let render_targets = [Some(ColorTargetState { // describes the shader the starting_data is being sent to
            format: self.pixel_format, // pixel format (rgba u8, etc.)
            blend: Some(BlendState::ALPHA_BLENDING), // describes how new pixels interact with old pixels. in our case we just replace old pixels
            write_mask: ColorWrites::ALL, //describes which color/alpha channels we write to. in our case its all of them
        })];


        let render_pipeline_descriptor = RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&pipeline_layout),

            vertex: VertexState { // defining the vertex shader
                module: &shader_module,
                entry_point: Some(&self.vertex_entry),
                buffers: &self.vertex_buffer_layouts, // specifically vertex buffers, as opposed to the bind groups defined in the pipeline layout descriptor
                compilation_options: Default::default(),
            },

            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList, // organizes vertices into triangles
                strip_index_format: None, // what
                front_face: FrontFace::Ccw, // if vertices aren't arranged counterclockwisely, the triangle is assumed to be facing the other way
                cull_mode: None,//Some(Face::Back),
                polygon_mode: PolygonMode::Fill, // fills polygons instead of making outlines
                unclipped_depth: false, //what
                conservative: false, //what
            },

            fragment: Some(FragmentState { // defining the fragment shader
                module: &shader_module,
                entry_point: Some(&self.fragment_entry),
                targets: &render_targets,
                compilation_options: Default::default(),
            }),

            depth_stencil: None,
            multisample: MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache:Default::default(),
        };

        let render_pipeline = self.device.create_render_pipeline(&render_pipeline_descriptor);

        self.reset();

        render_pipeline
    }
}