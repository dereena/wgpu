use wgpu::*;
use wgpu::rwh::{DisplayHandle, HandleError, HasDisplayHandle, RawDisplayHandle};
use glfw::Window;
use wgpu::hal::SurfaceError;
use crate::render::mesh::{make_triangle_mesh, Vertex,INDICES};
use crate::render::pipeline::PipelineBuilder;
use crate::render::bind_group::LayoutBuilder;
use crate::structs::uniforms::GpuUniform;
use crate::structs::buffers::{BindGroups, Buffers};

#[derive(Debug)]
pub struct State<'a> {
    pub instance: Instance, // "handle to the whole context"
    pub surface: Surface<'a>, // the thing that we're rendering to, "targets" the glfw window
    pub device: Device, // path to our gpu
    pub queue: Queue, // a cache where instructions are submitted
    pub config: SurfaceConfiguration, // yadda yadda
    pub size: (i32,i32), //surface size
    pub window: &'a mut Window, //mutable reference to our glfw window
    pub gpu_uniform: GpuUniform, //editable data that gets turned into buffers aspect ratio and stuffs
    pub render_pipeline: RenderPipeline, //thingy
    pub buffers: Buffers, //i created a struct that's just a list of buffers
    pub bind_groups: BindGroups, //same here
}

#[derive(Debug)]
struct GlfwDisplayHandle(RawDisplayHandle); //so basically the display taken by the instance and therefore everything else
// needs to have very specific traits so this pretty much just converts the handle into an enum with those traits
unsafe impl Send for GlfwDisplayHandle {}
unsafe impl Sync for GlfwDisplayHandle {}

impl HasDisplayHandle for GlfwDisplayHandle {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(unsafe { DisplayHandle::borrow_raw(self.0) })
    }
}


impl <'a> State<'a> {
    pub async fn new(window: &'a mut Window) -> Self {
        let size: (i32,i32) = window.get_framebuffer_size();
        let raw_display = window.display_handle().unwrap();
        let display_handle = Box::new(GlfwDisplayHandle(raw_display.into()));

        let instance_descriptor = wgpu::InstanceDescriptor { // instance descriptor doesnt implement default because display needs to be set explicitly
            backends: Backends::all(), // so instead we set backens and display and set the other defaults manually
            display:Some(display_handle),
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
        };

        let instance = Instance::new(instance_descriptor); // creates an instance based on the given config

        //dont ask why this stuff is unsafe
        let surface_target = unsafe {wgpu::SurfaceTargetUnsafe::from_window(window).unwrap()}; // probably a reference to the sruface that we're rendering to
        let surface = unsafe {instance.create_surface_unsafe(surface_target).unwrap()}; // the surface that we're rendering to

        let adapter_descriptor = wgpu::RequestAdapterOptionsBase { // adapter is the gpu ( i think ), these are the config settings
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface: Some(&surface),
            force_fallback_adapter: false, //idk what these two are
            apply_limit_buckets: Default::default(),
        };
        let adapter = instance.request_adapter(&adapter_descriptor).await.unwrap(); //creating the adapter hooray

        let device_descriptor = wgpu::DeviceDescriptor { // device config
            label: Some("Device"),
            ..Default::default()
        };

        let (device, queue) = adapter.request_device(&device_descriptor).await.unwrap(); // creates the device based on the config (also the device is different from the adapter don't ask how)


        /*
        let surface_capabilities = surface.get_capabilities(&adapter); //uhh
        let surface_format = surface_capabilities //uhhhhhh
            .formats
            .iter()
            .copied()
            .filter(|f | f.has_srgb_suffix())
            .next()
            .unwrap_or(surface_capabilities.formats[0]);
         */

        let config = surface.get_default_config(&adapter,size.0 as u32,size.1 as u32).unwrap(); //why is there so much config
        surface.configure(&device,&config); //woah

        /* this section is bind group/buffer stuffs*/

        let mut gpu_uniform = GpuUniform::new();
        gpu_uniform.update_aspect_ratio(&size);
        let gpu_uniform_buffer = gpu_uniform.make_data_buffer(&device);

        let gpu_uniform_bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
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
            label: Some("Gpu Data Bind Group Layout"),
        });



        let gpu_uniform_bind_group = device.create_bind_group(&BindGroupDescriptor {
            layout:&gpu_uniform_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: gpu_uniform_buffer.as_entire_binding(),
                }
            ],
            label: Some("Gpu Data Bind Group"),
        });

        let bind_group_layouts = [Some(&gpu_uniform_bind_group_layout)]; // this is a list of bind group layouts to be used when creating the pipeline (allocating locations, etc)

        let bind_groups:BindGroups = BindGroups {
            gpu_uniform_bind_group
        };

        let triangle_mesh = make_triangle_mesh(&device);
        let vertex_buffer = triangle_mesh.vertex_buffer;
        let index_buffer = triangle_mesh.index_buffer;

        let buffers:Buffers = Buffers {
            gpu_uniform_buffer,
            vertex_buffer,
            index_buffer,
        };

        let material_bind_group_layout:BindGroupLayout;
        let mut layout_builder = LayoutBuilder::new(&device);
        layout_builder.add_material();
        material_bind_group_layout = layout_builder.build_layout("Material Bind Group Layout");


        let render_pipeline:RenderPipeline;
        let mut render_pipeline_builder:PipelineBuilder = PipelineBuilder::new(&device); //create the default render pipeline
        render_pipeline_builder.set_shader_module( "vs_main","fs_main"); // set file path and stuff
        render_pipeline_builder.set_pixel_format(config.format); //set pixel format
        render_pipeline_builder.add_buffer_layout(Vertex::get_layout());
        render_pipeline_builder.add_bind_group_layouts(&bind_group_layouts);
        render_pipeline = render_pipeline_builder.build_pipeline("Render Pipeline").await;
        
        
        

        Self {
            instance,
            surface,
            device,
            queue,
            config,
            size,
            window,
            gpu_uniform,
            render_pipeline,
            buffers,
            bind_groups,
        }
    } //hooray we're done pls kill me



    pub fn render(&mut self) -> Result<(), SurfaceError>{
        // taking the surface that is being rendered to and creating a view of it

        let drawable = self.surface.get_current_texture(); // returns the state of a surface texture
        let surface_texture:SurfaceTexture;
        match drawable {
            wgpu::CurrentSurfaceTexture::Success(texture) => {surface_texture = texture},
            wgpu::CurrentSurfaceTexture::Suboptimal(texture) => {
                // the frame is valid, though reconfiguring the surface is recommended
                surface_texture = texture
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                // reconfigure the surface and wait for the next frame
                self.surface.configure(&self.device, &self.config);
                return Err(SurfaceError::Outdated)
            }
            wgpu::CurrentSurfaceTexture::Timeout => return Err(SurfaceError::Timeout),
            wgpu::CurrentSurfaceTexture::Occluded => return Err(SurfaceError::Occluded),
            wgpu::CurrentSurfaceTexture::Lost => return Err(SurfaceError::Lost),
            wgpu::CurrentSurfaceTexture::Validation => return Err(SurfaceError::Other("Validation")),
        }
        let image_view_descriptor = wgpu::TextureViewDescriptor::default();
        let image_view = surface_texture.texture.create_view(&image_view_descriptor); //uhhhh



        let command_encoder_descriptor = wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder")
        };
        let mut command_encoder = self.device.create_command_encoder(&command_encoder_descriptor); // encodes draw commands for the gpu



        let color_attachment = wgpu::RenderPassColorAttachment {
            view: &image_view,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color {
                    r: 0.80,
                    g: 0.05,
                    b: 0.05,
                    a: 1.0
                }),
                store: wgpu::StoreOp::Store,
            },
            depth_slice: Default::default(),
            resolve_target: None,
        };

        let render_pass_descriptor = wgpu::RenderPassDescriptor {
            label: Some("Render Pass"),
            color_attachments: &[Some(color_attachment)],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        };
        {
            let mut render_pass = command_encoder.begin_render_pass(&render_pass_descriptor);
            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_bind_group(0, &self.bind_groups.gpu_uniform_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.buffers.vertex_buffer.slice(..));
            render_pass.set_index_buffer( self.buffers.index_buffer.slice(..),wgpu::IndexFormat::Uint16);
            render_pass.draw_indexed(0..INDICES.len() as u32,0, 0..1);
        }
        self.queue.submit(std::iter::once(command_encoder.finish()));

        self.queue.present(surface_texture);

        Ok(())
    }



    pub fn update(&mut self) {
        self.queue.write_buffer(&self.buffers.gpu_uniform_buffer, 0, bytemuck::cast_slice(&[self.gpu_uniform]));
    }

    pub fn resize(&mut self, new_size: (i32, i32)) {
        if new_size.0 > 0 && new_size.1 > 0 {
            self.size = new_size;
            self.config.width = new_size.0 as u32;
            self.config.height = new_size.1 as u32;
            self.gpu_uniform.update_aspect_ratio(&new_size);
            self.surface.configure(&self.device, &self.config);
        }
    }



    pub fn update_surface(&mut self) {
        self.surface = self.instance.create_surface(self.window.render_context()).unwrap();
    }

}