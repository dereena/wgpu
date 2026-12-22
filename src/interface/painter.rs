//! This section is written by AI. Performance inconsistencies caused by switching to wgpu 30, which is necessitated by egui-wgpu, required the creation of a manual painter.
use std::collections::HashMap;
use bytemuck::{Pod, Zeroable};
use egui::epaint::{ImageDelta, Primitive};
use egui::{ClippedPrimitive, TextureId};
use wgpu::*;

const SHADER: &str = r#"
@group(0) @binding(0) var<uniform> screen: vec4<f32>; // xy = screen size in points
@group(1) @binding(0) var tex: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
}

@vertex
fn vs(@location(0) pos: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) color: vec4<f32>) -> Out {
    let clip = vec2<f32>(2.0 * pos.x / screen.x - 1.0, 1.0 - 2.0 * pos.y / screen.y);
    return Out(vec4<f32>(clip, 0.0, 1.0), uv, color);
}

// egui colors are premultiplied and in gamma space
@fragment
fn fs_gamma(in: Out) -> @location(0) vec4<f32> {
    return in.color * textureSample(tex, samp, in.uv);
}

// for sRGB surfaces, which expect linear output
@fragment
fn fs_srgb(in: Out) -> @location(0) vec4<f32> {
    let c = in.color * textureSample(tex, samp, in.uv);
    let low = c.rgb / 12.92;
    let high = pow((c.rgb + 0.055) / 1.055, vec3<f32>(2.4));
    return vec4<f32>(select(high, low, c.rgb <= vec3<f32>(0.04045)), c.a);
}
"#;

// same layout as egui's vertex, but owned by us so it can be Pod
#[derive(Copy, Clone, Pod, Zeroable)]
#[repr(C)]
struct GpuVertex {
    pos: [f32; 2],
    uv: [f32; 2],
    color: [u8; 4],
}

pub struct Painter {
    pipeline: RenderPipeline,
    texture_layout: BindGroupLayout,
    screen_buffer: Buffer,
    screen_bind_group: BindGroup,
    sampler: Sampler,
    textures: HashMap<TextureId, (Texture, BindGroup)>,
    vertices: Buffer,
    indices: Buffer,
}

fn buffer(device: &Device, size: u64, usage: BufferUsages) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("egui Buffer"),
        size,
        usage: usage | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Painter {
    pub fn new(device: &Device, format: TextureFormat) -> Self {
        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("egui Shader"),
            source: ShaderSource::Wgsl(SHADER.into()),
        });
        let screen_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("egui Screen Layout"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let texture_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("egui Texture Layout"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("egui Pipeline Layout"),
            bind_group_layouts: &[Some(&screen_layout), Some(&texture_layout)],
            immediate_size: 0,
        });
        let attributes = vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Unorm8x4];
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("egui Pipeline"),
            layout: Some(&layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: size_of::<GpuVertex>() as u64,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &attributes,
                })],
                compilation_options: Default::default(),
            },
            primitive: PrimitiveState::default(), // no culling
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some(if format.has_srgb_suffix() { "fs_srgb" } else { "fs_gamma" }),
                targets: &[Some(ColorTargetState {
                    format,
                    blend: Some(BlendState {
                        color: BlendComponent {
                            src_factor: BlendFactor::One,
                            dst_factor: BlendFactor::OneMinusSrcAlpha,
                            operation: BlendOperation::Add,
                        },
                        alpha: BlendComponent {
                            src_factor: BlendFactor::OneMinusDstAlpha,
                            dst_factor: BlendFactor::One,
                            operation: BlendOperation::Add,
                        },
                    }),
                    write_mask: ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        let screen_buffer = buffer(device, 16, BufferUsages::UNIFORM);
        let screen_bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("egui Screen Bind Group"),
            layout: &screen_layout,
            entries: &[BindGroupEntry { binding: 0, resource: screen_buffer.as_entire_binding() }],
        });
        let sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default() // clamps to edge
        });
        Self {
            pipeline,
            texture_layout,
            screen_buffer,
            screen_bind_group,
            sampler,
            textures: HashMap::new(),
            vertices: buffer(device, 64 * 1024, BufferUsages::VERTEX),
            indices: buffer(device, 64 * 1024, BufferUsages::INDEX),
        }
    }

    pub fn update_texture(&mut self, device: &Device, queue: &Queue, id: TextureId, delta: &ImageDelta) {
        let egui::ImageData::Color(image) = &delta.image;
        let pixels: Vec<u8> = image.pixels().iter().flat_map(|c| c.to_array()).collect();
        let size = Extent3d {
            width: image.resolution()[0] as u32,
            height: image.resolution()[1] as u32,
            depth_or_array_layers: 1,
        };

        // no position means "replace the whole texture"
        if delta.pos.is_none() {
            let texture = device.create_texture(&TextureDescriptor {
                label: Some("egui Texture"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba8Unorm,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None, // new in wgpu 31
            });
            let view = texture.create_view(&TextureViewDescriptor::default());
            let bind_group = device.create_bind_group(&BindGroupDescriptor {
                label: Some("egui Texture Bind Group"),
                layout: &self.texture_layout,
                entries: &[
                    BindGroupEntry { binding: 0, resource: BindingResource::TextureView(&view) },
                    BindGroupEntry { binding: 1, resource: BindingResource::Sampler(&self.sampler) },
                ],
            });
            self.textures.insert(id, (texture, bind_group));
        }

        let Some((texture, _)) = self.textures.get(&id) else { return };
        let [x, y] = delta.pos.unwrap_or([0, 0]);
        queue.write_texture(
            TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: Origin3d { x: x as u32, y: y as u32, z: 0 },
                aspect: TextureAspect::All,
            },
            &pixels,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * size.width),
                rows_per_image: Some(size.height),
            },
            size,
        );
    }

    pub fn free_texture(&mut self, id: &TextureId) {
        self.textures.remove(id);
    }

    /// Draw over `view`. `screen` is the UI size in points.
    pub fn paint(
        &mut self,
        device: &Device,
        queue: &Queue,
        encoder: &mut CommandEncoder,
        view: &TextureView,
        screen: [f32; 2],
        jobs: &[ClippedPrimitive],
    ) {
        // gather every mesh into one vertex buffer and one index buffer
        let mut vertices: Vec<GpuVertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();
        let mut draws = Vec::new();
        for job in jobs {
            if let Primitive::Mesh(mesh) = &job.primitive {
                let start = indices.len() as u32;
                let base_vertex = vertices.len() as i32;
                vertices.extend(mesh.vertices.iter().map(|v| GpuVertex {
                    pos: [v.pos.x, v.pos.y],
                    uv: [v.uv.x, v.uv.y],
                    color: v.color.to_array(),
                }));
                indices.extend_from_slice(&mesh.indices);
                draws.push((job.clip_rect, mesh.texture_id, start..indices.len() as u32, base_vertex));
            }
        }
        if draws.is_empty() {
            return;
        }

        let vertex_bytes: &[u8] = bytemuck::cast_slice(&vertices);
        let index_bytes: &[u8] = bytemuck::cast_slice(&indices);
        // grow only when needed, so most frames allocate no GPU memory
        if vertex_bytes.len() as u64 > self.vertices.size() {
            self.vertices = buffer(device, (vertex_bytes.len() as u64).next_power_of_two(), BufferUsages::VERTEX);
        }
        if index_bytes.len() as u64 > self.indices.size() {
            self.indices = buffer(device, (index_bytes.len() as u64).next_power_of_two(), BufferUsages::INDEX);
        }
        queue.write_buffer(&self.vertices, 0, vertex_bytes);
        queue.write_buffer(&self.indices, 0, index_bytes);
        queue.write_buffer(&self.screen_buffer, 0, bytemuck::cast_slice(&[screen[0], screen[1], 0.0, 0.0]));

        // measured from the surface itself, so the scissor rect can't go out of bounds
        let width = view.texture().width();
        let height = view.texture().height();
        let scale = [width as f32 / screen[0], height as f32 / screen[1]];

        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("egui Pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: Operations { load: LoadOp::Load, store: StoreOp::Store }, // keep the stars
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.screen_bind_group, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);

        for (clip, texture_id, range, base_vertex) in draws {
            let x0 = ((clip.min.x * scale[0]).round().max(0.0) as u32).min(width);
            let y0 = ((clip.min.y * scale[1]).round().max(0.0) as u32).min(height);
            let x1 = ((clip.max.x * scale[0]).round().max(0.0) as u32).min(width);
            let y1 = ((clip.max.y * scale[1]).round().max(0.0) as u32).min(height);
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            if let Some((_, bind_group)) = self.textures.get(&texture_id) {
                pass.set_scissor_rect(x0, y0, x1 - x0, y1 - y0);
                pass.set_bind_group(1, bind_group, &[]);
                pass.draw_indexed(range, base_vertex, 0..1);
            }
        }
    }
}