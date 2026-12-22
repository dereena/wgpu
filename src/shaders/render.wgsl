@group(0) @binding(0) var<uniform> gpu_uniform:GPUUniform;
@group(0) @binding(1) var<storage, read> circles: array<Circle>;

struct GPUUniform {
    constants:Constants,
    camera: Camera,
    aspect_ratio: f32,
    accumulated_dt:f32,
    dt:f32,
    radius:f32,
}

struct Constants {
    GRAVITY:f32,
    AU:f32,
    EPSILON:f32,
    M_SUN:f32,
    WORKGROUP_SIZE:u32,
    _thing:u32,
    _thing_1:u32,
    _thing_2:u32,
}

struct Camera {
    cam_target:vec2<f32>,
    zoom:f32,
}



struct Circle {
    position:vec2<f32>,
    position_old:vec2<f32>,
    radius:f32,
    color:u32,
}


struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) color:vec4<f32>,

}

struct VertexOut {
    @builtin(position) abs_position:vec4<f32>,
    @location(0) color:vec4<f32>,
    @location(1) local_position:vec2<f32>,
}

const FIXED_DT:f32 = (1.0/60.0);

@vertex
fn vs_main(vertex: VertexIn, @builtin (instance_index) instance_id:u32) -> VertexOut {
    var out:VertexOut;

    let circle:Circle = circles[instance_id];
    let circle_color = unpack4x8unorm(circle.color);
    let circle_radius = circle.radius;

    let aspect_ratio = gpu_uniform.aspect_ratio;
    let camera = gpu_uniform.camera;
    let cam_target_vec3 = vec3<f32>(camera.cam_target, 0.0);
    var circle_position = vec3<f32>(lerp_position(instance_id),0.0) * camera.zoom;
    circle_position.x /= aspect_ratio; // without this, stretching the screen moves objects away from the center, with this they stay in place


    let position:vec3<f32> = vec3<f32>(vertex.position.x / aspect_ratio,vertex.position.y,vertex.position.z);
    let local_position:vec2<f32> = position.xy;
    var abs_position = vec4<f32>((position * circle.radius * camera.zoom * gpu_uniform.radius + circle_position - cam_target_vec3),1.0);


    out.abs_position = abs_position;
    out.color = circle_color;
    out.local_position = local_position;
    return out;
}

@fragment
fn fs_main(frag: VertexOut) -> @location(0) vec4<f32> {
    let pos = frag.local_position;
    let x_new = pos.x  * gpu_uniform.aspect_ratio;
    let y_new = pos.y;
    let mag = x_new * x_new + y_new * y_new;
    if (mag > 1.0) {
        discard;
    }
    return frag.color;
}


fn lerp_position(id:u32) -> vec2<f32> {
    let old_position = circles[id].position_old;
    let new_position = circles[id].position;
    var a = gpu_uniform.accumulated_dt / FIXED_DT;
    a = min(a,1.0);
    let lerped = mix(old_position,new_position,a);

    return lerped;
}