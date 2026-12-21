use bytemuck::AnyBitPattern;
use wgpu::*;
use wgpu::rwh::{DisplayHandle, HandleError, HasDisplayHandle, RawDisplayHandle};
use glfw::Window;
use wgpu::hal::SurfaceError;
use crate::render::mesh::{make_triangle_mesh, Vertex, INDICES};
use crate::render::render_pipeline::RenderPipelineBuilder;
use crate::compute::body::BodyBuffers;
use crate::compute::compute_pipeline::ComputePipelineBuilder;
use crate::consts::{FIXED_DT, STAR_COUNT, WORKGROUP_SIZE, ACCUMULATOR_MAX, SUBSTEPS};
use crate::storage::bind_group_layout::LayoutBuilder;
use crate::storage::bind_group::{BindGroupBuilder, BindGroups};
use crate::storage::buffer::{RenderBuffers, ComputeBuffers, create_buffer_empty, get_data};
use crate::misc::uniforms::GPUUniform;
use crate::misc::circle::Circle;
use crate::interface::camera::Camera;

#[derive(Debug)]
pub struct State<'a> {
    pub instance: Instance, // "handle to the whole context"
    pub surface: Surface<'a>, // the thing that we're rendering to, "targets" the glfw window
    pub device: Device, // path to our gpu
    pub queue: Queue, // a cache where instructions are submitted
    pub config: SurfaceConfiguration, // yadda yadda
    pub size: (i32,i32), // logical (internal) size
    pub framebuffer_size: (i32,i32), //visual size (its different because mac is weird
    pub window: &'a mut Window, //mutable reference to our glfw window
    pub camera: Camera,
    pub gpu_uniform: GPUUniform, //editable starting_data that gets turned into buffers aspect ratio and stuffs
    pub render_pipeline: RenderPipeline, //thingy
    pub position_pipeline: ComputePipeline,
    pub acceleration_pipeline: ComputePipeline,
    pub render_buffers: RenderBuffers, //i created a struct that's just a list of buffers
    pub compute_buffers: ComputeBuffers,
    pub temp_buffer: Buffer,
    pub bind_groups: BindGroups, //same here
    pub accumulated_dt:f32,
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


        /* setting up the window and stuff */

        let size = window.get_size(); // internal window size, used for camera movements and such
        let framebuffer_size = window.get_framebuffer_size(); // outer, more accurate based on mac scaling, for rendering
        let raw_display = window.display_handle().unwrap();
        let display_handle = Box::new(GlfwDisplayHandle(raw_display.into()));

        let camera = Camera::new();

        /* connecting to all of the thingies (instance,surface,device,queue,encoder, etc) */


        let instance_descriptor = InstanceDescriptor { // instance descriptor doesnt implement default because display needs to be set explicitly
            backends: Backends::all(), // so instead we set backends and display and set the other defaults manually
            display:Some(display_handle),
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
        };

        let instance = Instance::new(instance_descriptor); // creates an instance based on the given config

        //dont ask why this stuff is unsafe
        let surface_target = unsafe {SurfaceTargetUnsafe::from_window(window).unwrap()}; // probably a reference to the surface that we're rendering to
        let surface = unsafe {instance.create_surface_unsafe(surface_target).unwrap()}; // the surface that we're rendering to

        let adapter_descriptor = RequestAdapterOptionsBase { // adapter is the gpu ( i think ), these are the config settings
            power_preference: PowerPreference::None,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false, //idk what these two are
            apply_limit_buckets: Default::default(),
        };
        let adapter = instance.request_adapter(&adapter_descriptor).await.unwrap(); //creating the adapter hooray

        let mut required_limits = Limits::default();
        required_limits.max_storage_buffers_per_shader_stage = 16;

        let device_descriptor = DeviceDescriptor { // device config
            label: Some("Device"),
            required_limits,
            ..Default::default()
        };

        let (device, queue) = adapter.request_device(&device_descriptor).await.unwrap(); // creates the device based on the config (also the device is different from the adapter don't ask how)

        let mut config = surface.get_default_config(&adapter,framebuffer_size.0 as u32,framebuffer_size.1 as u32).unwrap(); //why is there so much config
        config.present_mode = PresentMode::AutoVsync;
        surface.configure(&device,&config); //woah



        /* setting up buffers and bind groups for the render pipeline */

        let (bodies,body_buffers) = BodyBuffers::new(&device);
        let circle_buffer = Circle::create_buffer(&bodies,&device);
        let output_buffer = create_buffer_empty(circle_buffer.size(),BufferUsages::COPY_SRC | BufferUsages::STORAGE, "Compute Output Data Buffer", &device);
        let triangle_mesh = make_triangle_mesh(&device); //getting the vertices and indices of the triangles
        let vertex_buffer = triangle_mesh.vertex_buffer; //allocating to their own separate buffers
        let index_buffer = triangle_mesh.index_buffer; //"




        let mut gpu_uniform = GPUUniform::new(); // creating an empty struct of some starting_data (camera,aspect ratio, etc) that we want to pass to the gpu
        gpu_uniform.update_aspect_ratio(&framebuffer_size); //update the aspect ratio with the most modern value
        gpu_uniform.camera = camera.to_raw();
        let gpu_uniform_buffer = gpu_uniform.make_data_buffer(&device); // turn the struct's starting_data into a buffer


        let mut layout_builder = LayoutBuilder::new(&device); // struct that creates bind group layouts


        let mut bind_group_layouts:Vec<Option<&BindGroupLayout>> = Vec::new(); // this is a list of bind group layouts to be used when creating the pipeline (allocating locations, etc)
        let render_pipeline:RenderPipeline;
        let render_bind_group:BindGroup;
        let render_bind_group_layout:BindGroupLayout;



        {
            layout_builder.add_material(); // creates a layout entry for a material (used for textures)
            let _material_bind_group_layout = layout_builder.build_layout("Material Bind Group Layout"); //creates a layout based on the entry


            layout_builder.add_uniform();
            layout_builder.add_entry(ShaderStages::VERTEX, BufferBindingType::Storage { read_only: true });
            render_bind_group_layout = layout_builder.build_layout("GPU Uniform Bind Group Layout"); //creates a layout based on the entry


            let mut bind_group_builder = BindGroupBuilder::new(&device); // struct that creates bind groups based on layouts and buffers
            bind_group_builder.add_buffer(&gpu_uniform_buffer); // creates a bind group entry for a uniform
            bind_group_builder.add_buffer(&circle_buffer);
            bind_group_builder.set_layout(&render_bind_group_layout, &mut bind_group_layouts); // assigns the bind group layout to the input !!! MAKE SURE TO DO THIS BEFORE BUILDING A BIND GROUP !!!
            render_bind_group = bind_group_builder.build_bind_group("Render Bind Group"); //builds a bind group based on the entry


            /* creating the render_pipeline */


            let mut render_pipeline_builder: RenderPipelineBuilder = RenderPipelineBuilder::new(&device); //create the default render pipeline
            render_pipeline_builder.set_shader_module("vs_main", "fs_main"); // set file path and stuff
            render_pipeline_builder.set_pixel_format(config.format); //set pixel format
            render_pipeline_builder.add_vertex_buffer_layout(Vertex::get_layout());
            render_pipeline_builder.add_bind_group_layouts(&bind_group_layouts);
            render_pipeline = render_pipeline_builder.build("Render Pipeline").await;
        }



        /* creating buffers and bind groups for compute pipeline */



        bind_group_layouts.clear();

        let compute_bind_group_layout:BindGroupLayout;
        let compute_bind_group:BindGroup;

        let position_pipeline:ComputePipeline;
        let acceleration_pipeline:ComputePipeline;
        let initial_pipeline:ComputePipeline;

        {

            layout_builder.add_computes(false, 5); // circle buffer, output buffer, and the physics data buffers
            layout_builder.add_computes(true, 3); // mass, radius, and color buffers (constants)
            layout_builder.add_uniform();
            compute_bind_group_layout = layout_builder.build_layout("Compute Bind Group Layout"); //creates a layout based on the entry
            let mut compute_bind_group_builder = BindGroupBuilder::new(&device);
            compute_bind_group_builder.add_buffer(&circle_buffer);
            compute_bind_group_builder.add_buffer(&output_buffer);
            compute_bind_group_builder.add_body_buffers(&body_buffers);
            compute_bind_group_builder.add_buffer(&gpu_uniform_buffer);
            compute_bind_group_builder.set_layout(&compute_bind_group_layout, &mut bind_group_layouts);
            compute_bind_group = compute_bind_group_builder.build_bind_group("Compute Bind Group");
        }

        {
            let mut position_pipeline_builder = ComputePipelineBuilder::new(&device);
            position_pipeline_builder.add_bind_group_layouts(&bind_group_layouts);
            position_pipeline = position_pipeline_builder.build("Position Pipeline", Some("position_pass"));

            let mut acceleration_pipeline_builder = ComputePipelineBuilder::new(&device);
            acceleration_pipeline_builder.add_bind_group_layouts(&bind_group_layouts);
            acceleration_pipeline = acceleration_pipeline_builder.build("Acceleration Pipeline", Some("acceleration_velocity_pass"));

            let mut initial_pipeline_builder = ComputePipelineBuilder::new(&device);
            initial_pipeline_builder.add_bind_group_layouts(&bind_group_layouts);
            initial_pipeline = initial_pipeline_builder.build("Initial Pipeline", Some("initial_pass"));
        }

        let command_encoder_descriptor = CommandEncoderDescriptor {
            label: Some("Encoder")
        };
        let mut command_encoder = device.create_command_encoder(&command_encoder_descriptor); // encodes draw commands for the gpu


        let initial_pass_descriptor = ComputePassDescriptor {
            label: Some("Initial Pass"),
            timestamp_writes: None,
        };

        let element_count = STAR_COUNT;

        let dispatch_size = element_count.div_ceil(WORKGROUP_SIZE);
        
        {
            let mut compute_pass = command_encoder.begin_compute_pass(&initial_pass_descriptor);
            compute_pass.set_bind_group(0, &compute_bind_group, &[]);
            compute_pass.set_pipeline(&initial_pipeline);
            compute_pass.dispatch_workgroups(dispatch_size, 1, 1);
        }
        queue.submit(std::iter::once(command_encoder.finish()));

        /* setting up the bind groups and buffers for storage in State */

        let temp_buffer = create_buffer_empty(circle_buffer.size(),BufferUsages::COPY_DST | BufferUsages::MAP_READ, "temp", &device);

        let bind_groups:BindGroups = BindGroups {
            render_bind_group,
            compute_bind_group,
        };

        let render_buffers:RenderBuffers = RenderBuffers {
            gpu_uniform_buffer,
            vertex_buffer,
            index_buffer,
        };

        let compute_buffers:ComputeBuffers = ComputeBuffers {
            circle_buffer,
            output_buffer,
            body_buffers,
        };

        let accumulated_dt:f32 = 0.0;

        let state = Self {
            instance,
            surface,
            device,
            queue,
            config,
            size,
            framebuffer_size,
            window,
            camera,
            gpu_uniform,
            render_pipeline,
            position_pipeline,
            acceleration_pipeline,
            temp_buffer,
            render_buffers,
            compute_buffers,
            bind_groups,
            accumulated_dt,
        };
        state
    } //hooray we're done pls kill me


    pub fn render(&mut self) -> Result<(), SurfaceError> {
        // taking the surface that is being rendered to and creating a view of it
        let drawable = self.surface.get_current_texture(); // returns the state of a surface texture
        let surface_texture: SurfaceTexture;
        match drawable {
            CurrentSurfaceTexture::Success(texture) => { surface_texture = texture },
            CurrentSurfaceTexture::Suboptimal(texture) => {
                // the frame is valid, though reconfiguring the surface is recommended
                surface_texture = texture
            }
            CurrentSurfaceTexture::Outdated => {
                // reconfigure the surface and wait for the next frame
                self.surface.configure(&self.device, &self.config);
                return Err(SurfaceError::Outdated)
            }
            CurrentSurfaceTexture::Timeout => return Err(SurfaceError::Timeout),
            CurrentSurfaceTexture::Occluded => return Err(SurfaceError::Occluded),
            CurrentSurfaceTexture::Lost => return Err(SurfaceError::Lost),
            CurrentSurfaceTexture::Validation => return Err(SurfaceError::Other("Validation")),
        }
        let image_view_descriptor = TextureViewDescriptor::default();
        let image_view = surface_texture.texture.create_view(&image_view_descriptor); //uhhh


        let command_encoder_descriptor = CommandEncoderDescriptor {
            label: Some("Encoder")
        };
        let mut command_encoder = self.device.create_command_encoder(&command_encoder_descriptor); // encodes draw commands for the gpu


        let color_attachment = RenderPassColorAttachment {
            view: &image_view,
            ops: Operations {
                load: LoadOp::Clear(Color {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                }),
                store: StoreOp::Store,
            },
            depth_slice: Default::default(),
            resolve_target: None,
        };

        let render_pass_descriptor = RenderPassDescriptor {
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
            render_pass.set_bind_group(0, &self.bind_groups.render_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.render_buffers.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.render_buffers.index_buffer.slice(..), IndexFormat::Uint16);
            render_pass.draw_indexed(0..INDICES.len() as u32, 0, 0..STAR_COUNT);
        }
        self.queue.submit(std::iter::once(command_encoder.finish()));


        self.queue.present(surface_texture);
        Ok(())
    }

    pub fn compute(&mut self) {
        let command_encoder_descriptor = CommandEncoderDescriptor {
            label: Some("Encoder")
        };
        let mut command_encoder = self.device.create_command_encoder(&command_encoder_descriptor); // encodes draw commands for the gpu

        let compute_pass_descriptor = ComputePassDescriptor {
            label: Some("Compute Pass"),
            timestamp_writes: None,
        };

        let element_count = self.compute_buffers.circle_buffer.size() / size_of::<Circle>() as u64;

        let dispatch_size = element_count.div_ceil(64) as u32;
        {
            let mut compute_pass = command_encoder.begin_compute_pass(&compute_pass_descriptor);
            compute_pass.set_bind_group(0, &self.bind_groups.compute_bind_group, &[]);

            while self.accumulated_dt >= FIXED_DT {
                self.set_dt();
                for _ in 0..SUBSTEPS {
                    compute_pass.set_pipeline(&self.position_pipeline);
                    compute_pass.dispatch_workgroups(dispatch_size, 1, 1);
                    compute_pass.set_pipeline(&self.acceleration_pipeline);
                    compute_pass.dispatch_workgroups(dispatch_size, 1, 1);
                }
                self.decumulate_dt();
            }

        }

        self.queue.submit(std::iter::once(command_encoder.finish()));

    }

    pub fn request_data<T: AnyBitPattern>(&mut self) -> Vec<T> {
            let command_encoder_descriptor = CommandEncoderDescriptor {
                label: Some("Compute Encoder")
            };
            let mut command_encoder = self.device.create_command_encoder(&command_encoder_descriptor); // encodes draw commands for the gpu
            command_encoder.copy_buffer_to_buffer(&self.compute_buffers.output_buffer, 0, &self.temp_buffer, 0, self.compute_buffers.output_buffer.size());
            self.queue.submit(std::iter::once(command_encoder.finish()));
            let data = get_data(&mut self.temp_buffer, &self.device);
            let output_data: Vec<T> = bytemuck::cast_slice(&data).to_vec();
            output_data
    }

    pub fn print_data(&mut self) {
        let data = self.request_data::<Circle>();
        for circle in data {
            println!("{circle:?}");
        }
        println!();
    }

    pub fn update(&mut self) {
        self.queue.write_buffer(&self.render_buffers.gpu_uniform_buffer, 0, &bytemuck::cast_slice(&[self.gpu_uniform]));
    }

    pub fn resize(&mut self, new_size: (i32, i32)) {
        if new_size.0 > 0 && new_size.1 > 0 {
            self.framebuffer_size = new_size;
            self.config.width = new_size.0 as u32;
            self.config.height = new_size.1 as u32;
            self.gpu_uniform.update_aspect_ratio(&new_size);
            self.surface.configure(&self.device, &self.config);
        }
    }

    pub fn update_camera(&mut self) {
        self.gpu_uniform.camera = self.camera.to_raw();
    }

    pub fn update_surface(&mut self) {
        self.surface = self.instance.create_surface(self.window.render_context()).unwrap();
    }

    pub fn accumulate_dt(&mut self) {
        self.accumulated_dt += FIXED_DT.abs();
        self.accumulated_dt = f32::min(self.accumulated_dt, ACCUMULATOR_MAX);
    }

    pub fn set_dt(&mut self) {
        self.gpu_uniform.dt = FIXED_DT /* * timescale */ / SUBSTEPS as f32;
    }

    pub fn decumulate_dt(&mut self) {
        self.accumulated_dt -= FIXED_DT.abs();
    }

}
