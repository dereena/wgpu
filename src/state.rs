use crate::compute::body::BodyBuffers;
use crate::compute::compute_pipeline::ComputePipelineBuilder;
use crate::consts::{FIXED_DT, NEW_STAR, RADIUS_LOWER_BOUND, RADIUS_UPPER_BOUND, STAR_COUNT, STAR_COUNT_LOWER_BOUND, STAR_COUNT_UPPER_BOUND, SUBSTEPS, TIMESCALE_LOWER_BOUND, TIMESCALE_UPPER_BOUND, WORKGROUP_SIZE};
use crate::consts::{ZOOM_LOWER_BOUND, ZOOM_UPPER_BOUND};
use crate::interface::camera::Camera;
use crate::interface::egui::EguiResources;
use crate::interface::uniforms::GPUUniform;
use crate::render::circle::Circle;
use crate::render::mesh::{INDICES, Vertex, make_triangle_mesh};
use crate::render::render_pipeline::RenderPipelineBuilder;
use crate::storage::bind_group::{BindGroupBuilder, BindGroups};
use crate::storage::bind_group_layout::{BindGroupLayouts, LayoutBuilder};
use crate::storage::buffer::{ComputeBuffers, RenderBuffers, create_buffer_empty, get_data};
use bytemuck::AnyBitPattern;
use egui::*;
use glfw::Window;
use wgpu::hal::SurfaceError;
use wgpu::rwh::{DisplayHandle, HandleError, HasDisplayHandle, RawDisplayHandle};
use wgpu::*;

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
    pub initial_pipeline: ComputePipeline,
    pub shift_pipeline: ComputePipeline,
    pub render_buffers: RenderBuffers, //i created a struct that's just a list of buffers
    pub compute_buffers: ComputeBuffers,
    pub temp_buffer: Buffer,
    pub bind_group_layouts: BindGroupLayouts,
    pub bind_groups: BindGroups, //same here
    pub num_bodies:u32,
    pub star_count:u32,
    pub accumulated_dt:f32,
    pub egui: EguiResources,
    pub timescale:f32,
    pub paused:bool,
    pub dt:f32,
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

        let (bodies,body_buffers) = BodyBuffers::new(STAR_COUNT,&device);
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


            let mut render_bind_group_builder = BindGroupBuilder::new(&device); // struct that creates bind groups based on layouts and buffers
            render_bind_group_builder.add_buffer(&gpu_uniform_buffer); // creates a bind group entry for a uniform
            render_bind_group_builder.add_buffer(&circle_buffer);
            render_bind_group_builder.set_layout(&render_bind_group_layout, &mut bind_group_layouts); // assigns the bind group layout to the input !!! MAKE SURE TO DO THIS BEFORE BUILDING A BIND GROUP !!!
            render_bind_group = render_bind_group_builder.build_bind_group("Render Bind Group"); //builds a bind group based on the entry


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
        let shift_pipeline:ComputePipeline;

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

            let mut shift_pipeline_builder = ComputePipelineBuilder::new(&device);
            shift_pipeline_builder.add_bind_group_layouts(&bind_group_layouts);
            shift_pipeline = shift_pipeline_builder.build("Shift Pipeline", Some("shift_pass"));
        }
        /* setting up the bind groups and buffers for storage in State */

        let temp_buffer = create_buffer_empty(circle_buffer.size(),BufferUsages::COPY_DST | BufferUsages::MAP_READ, "temp", &device);

        let bind_group_layouts:BindGroupLayouts = BindGroupLayouts {
          render_bind_group_layout,
          compute_bind_group_layout,
        };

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

        let egui = EguiResources::new(&device, config.format);
        let paused = true;
        let timescale = 1.0;
        let dt = FIXED_DT;
        let num_bodies = bodies.len() as u32;
        let star_count = num_bodies;

        let mut state = Self {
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
            initial_pipeline,
            shift_pipeline,
            temp_buffer,
            render_buffers,
            compute_buffers,
            bind_group_layouts,
            bind_groups,
            num_bodies,
            star_count,
            accumulated_dt,
            egui,
            paused,
            timescale,
            dt,
        };

        state.init_buffers();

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
            render_pass.draw_indexed(0..INDICES.len() as u32, 0, 0..self.num_bodies);
        }
        self.queue.submit(std::iter::once(command_encoder.finish()));

        self.draw_ui(&image_view); // after the stars, before presenting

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
                for _ in 0..SUBSTEPS {
                    self.gpu_uniform.dt = self.timescale.signum() * (self.dt / SUBSTEPS as f32);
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


    fn init_buffers(&mut self) {
        let command_encoder_descriptor = CommandEncoderDescriptor {
            label: Some("Encoder")
        };
        let mut command_encoder = self.device.create_command_encoder(&command_encoder_descriptor); // encodes draw commands for the gpu


        let initial_pass_descriptor = ComputePassDescriptor {
            label: Some("Initial Pass"),
            timestamp_writes: None,
        };

        let element_count = self.num_bodies;

        let dispatch_size = element_count.div_ceil(WORKGROUP_SIZE);

        {
            let mut compute_pass = command_encoder.begin_compute_pass(&initial_pass_descriptor);
            compute_pass.set_bind_group(0, &self.bind_groups.compute_bind_group, &[]);
            compute_pass.set_pipeline(&self.initial_pipeline);
            compute_pass.dispatch_workgroups(dispatch_size, 1, 1);
            if NEW_STAR {
                compute_pass.set_pipeline(&self.shift_pipeline);
                compute_pass.dispatch_workgroups(dispatch_size, 1, 1);
            }
        }
        self.queue.submit(std::iter::once(command_encoder.finish()));
        self.compute();
    }

    fn draw_ui(&mut self, view: &TextureView) {
        let mut camera_changed = false;

        self.egui.draw(&self.device, &self.queue, view, self.window, |ctx| {

            use egui::{FontId, FontFamily, TextStyle};
            use std::collections::BTreeMap;

            let text_styles: BTreeMap<_, _> = [
                (TextStyle::Body, FontId::new(18.0, FontFamily::Proportional)),
                (TextStyle::Button, FontId::new(18.0, FontFamily::Proportional)),
                (TextStyle::Heading, FontId::new(26.0, FontFamily::Proportional)),
                (TextStyle::Small, FontId::new(14.0, FontFamily::Proportional)),
                (TextStyle::Monospace, FontId::new(16.0, FontFamily::Monospace)),
            ].into();

            ctx.all_styles_mut(move |style| {
                style.text_styles = text_styles.clone();
            });

            egui::Window::new("Config").default_pos([10.0, 10.0]).show(ctx, |ui| {
                ui.label(format!("FPS: {:.0}", ui.input(|i| 1.0/i.stable_dt)));
                let star_count = Slider::new(&mut self.star_count, STAR_COUNT_LOWER_BOUND..=STAR_COUNT_UPPER_BOUND).text("Star Count");



                let zoom = Slider::new(&mut self.camera.zoom, ZOOM_LOWER_BOUND..=ZOOM_UPPER_BOUND)
                    .logarithmic(true)
                    .text("Zoom");

                let radius = Slider::new(&mut self.gpu_uniform.radius, RADIUS_LOWER_BOUND..=RADIUS_UPPER_BOUND).logarithmic(true).text("Radius");
                let timescale = Slider::new(&mut self.timescale, TIMESCALE_LOWER_BOUND..=TIMESCALE_UPPER_BOUND).text("Timescale");
                ui.add(star_count);
                camera_changed |= ui.add(zoom).changed();
                ui.add(radius);
                ui.add(timescale);

                ui.checkbox(&mut self.paused, "Paused");
                if ui.button("Reset view").clicked() {
                    self.camera = Camera::new();
                    camera_changed = true;
                }
            });
        });

        if camera_changed {
            self.update_camera();
        }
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

    pub fn reset_buffers(&mut self) {

        let (new_bodies,new_body_buffers) = BodyBuffers::new(self.star_count as usize,&self.device);
        let new_circle_buffer = Circle::create_buffer(&new_bodies,&self.device);
        let new_output_buffer = create_buffer_empty(new_circle_buffer.size(),BufferUsages::COPY_SRC | BufferUsages::STORAGE, "Compute Output Data Buffer", &self.device);
        self.compute_buffers.body_buffers = new_body_buffers;
        self.compute_buffers.circle_buffer = new_circle_buffer;
        self.compute_buffers.output_buffer = new_output_buffer;


        self.num_bodies = self.star_count;
        self.reset_bind_groups();
        self.init_buffers();

    }

    pub fn reset_bind_groups(&mut self) {
        let mut bind_group_layouts:Vec<Option<&BindGroupLayout>> = Vec::new();
        let render_bind_group: BindGroup;
        let compute_bind_group: BindGroup;

        {
            let mut render_bind_group_builder = BindGroupBuilder::new(&self.device);
            render_bind_group_builder.add_buffer(&self.render_buffers.gpu_uniform_buffer);
            render_bind_group_builder.add_buffer(&self.compute_buffers.circle_buffer);
            render_bind_group_builder.set_layout(&self.bind_group_layouts.render_bind_group_layout, &mut bind_group_layouts);
            render_bind_group = render_bind_group_builder.build_bind_group("Render Bind Group");
        }


        {
            let mut compute_bind_group_builder = BindGroupBuilder::new(&self.device);
            compute_bind_group_builder.add_buffer(&self.compute_buffers.circle_buffer);
            compute_bind_group_builder.add_buffer(&self.compute_buffers.output_buffer);
            compute_bind_group_builder.add_body_buffers(&self.compute_buffers.body_buffers);
            compute_bind_group_builder.add_buffer(&self.render_buffers.gpu_uniform_buffer);
            compute_bind_group_builder.set_layout(&self.bind_group_layouts.compute_bind_group_layout, &mut bind_group_layouts);
            compute_bind_group = compute_bind_group_builder.build_bind_group("Compute Bind Group");
        }

        self.bind_groups.compute_bind_group = compute_bind_group;
        self.bind_groups.render_bind_group = render_bind_group;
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

    pub fn accumulate_dt(&mut self, dt:f32) {
        if !self.paused {
            self.accumulated_dt += dt * self.timescale.abs();
            //self.accumulated_dt = self.accumulated_dt.min(ACCUMULATOR_MAX * self.timescale.abs());
            self.gpu_uniform.accumulated_dt = self.accumulated_dt;
        }
    }

    pub fn decumulate_dt(&mut self) {
        self.accumulated_dt -= FIXED_DT;
        self.gpu_uniform.accumulated_dt -= FIXED_DT;
    }


}