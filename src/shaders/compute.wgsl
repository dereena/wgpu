//body buffers MAKE SURE THESE ARE THE SAME ORDER AS BIND_GROUP.RS
@group(0) @binding(0) var<storage, read_write> circles: array<Circle>;
@group(0) @binding(1) var<storage, read_write> output: array<Circle>;
@group(0) @binding(2) var<storage, read_write> positions: array<vec2<f32>>;
@group(0) @binding(3) var<storage, read_write> velocities: array<vec2<f32>>;
@group(0) @binding(4) var<storage, read_write> accelerations: array<vec2<f32>>;
@group(0) @binding(5) var<storage, read> colors: array<vec4<f32>>;
@group(0) @binding(6) var<storage, read> masses: array<f32>;
@group(0) @binding(7) var<storage, read> radii: array<f32>;
@group(0) @binding(8) var<uniform> gpu_uniform:GPUUniform;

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

struct Body {
    position:vec2<f32>,
    velocity:vec2<f32>,
    acceleration:vec2<f32>,
    mass:f32,
    radius:f32,
    color:u32
}

const workgroup_x:u32 = 64;

// Tells wgpu that this function is a valid compute pipeline entry_point
@compute
// Specifies the "dimension" of this work group
@workgroup_size(workgroup_x,1,1)
fn position_pass(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {

    let id = global_invocation_id.x;
    let total = arrayLength(&positions);
    if (id >= total) {
        return;
    }
    let dt = gpu_uniform.dt;
    let new_position = compute_position(id,dt);
    circles[id] = Circle(new_position,positions[id],radii[id],pack4x8unorm(colors[id]));
    positions[id] = new_position;

}

@compute
@workgroup_size(workgroup_x,1,1)
fn acceleration_velocity_pass(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let dt = gpu_uniform.dt;
    let id = global_invocation_id.x;
    let total = arrayLength(&positions);
    if (id >= total) {
        return;
    }

    let old_position = circles[id].position; //last frame's starting_data
    let new_position = positions[id];
    let new_acceleration = compute_acceleration(id);
    let new_velocity = compute_velocity(id,dt,new_acceleration);
    accelerations[id] = new_acceleration;
    velocities[id] = new_velocity;



    output[id] = circles[id];
}

@compute
@workgroup_size(workgroup_x,1,1)
fn initial_pass(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let id = global_invocation_id.x;
    let total = arrayLength(&positions);
    if (id >= total) {
        return;
    }
    
    let acceleration = compute_acceleration(id);
    accelerations[id] = acceleration;

    if (id == 0) {
        return;
    }

    let black_hole_acceleration = compute_acceleration(0);
    let radial = positions[id] - positions[0];
    let r = length(radial);
    let radial_unit = radial / r;
    let relative_acceleration = acceleration - black_hole_acceleration;
    let inward_acceleration = -dot(relative_acceleration,radial_unit);
    let speed = sqrt(r * max(inward_acceleration,0.0));
    let tangent = vec2<f32>(-radial_unit.y, radial_unit.x);
    velocities[id] = tangent * speed;
}

@compute
@workgroup_size(workgroup_x, 1, 1)
fn shift_pass(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let id = global_id.x;
    let total = arrayLength(&positions);

    if (id >= total) {
        return;
    }

    if (id == arrayLength(&positions) - 1) {
        velocities[id] /= 2.0;
    }
    positions[id] -= vec2<f32>(17.0 * gpu_uniform.constants.AU,-5.0 * gpu_uniform.constants.AU);

    velocities[id] -= vec2<f32>(0.45 * gpu_uniform.constants.AU, 1.603125 * gpu_uniform.constants.AU);



    circles[id] = Circle(
        positions[id],
        positions[id],
        radii[id],
        pack4x8unorm(colors[id])
    );
}

fn compute_position(i:u32,dt:f32) -> vec2<f32> {
    let length = arrayLength(&positions);
    let position = positions[i];
    let velocity = velocities[i];
    let acceleration = accelerations[i];
    let new_position = position + velocity * dt + 0.5 * acceleration * dt * dt;
    return new_position;
}

fn compute_acceleration(i:u32) -> vec2<f32> {
    let EPSILON_SQUARED = gpu_uniform.constants.EPSILON * gpu_uniform.constants.EPSILON;
    let GRAVITY= gpu_uniform.constants.GRAVITY;
    let length = arrayLength(&positions);
    var new_acceleration = vec2<f32>(0.0,0.0);
    for (var j:u32 = 0; j < length; j++) {
        if (i == j) {continue;}
        let my_position = positions[i];
        let your_position = positions[j];
        let displacement = my_position - your_position;
        let distance_squared = displacement.x * displacement.x + displacement.y * displacement.y;
        let epsilon_distance = distance_squared + EPSILON_SQUARED;
        let inv_distance = 1.0 / sqrt(epsilon_distance);
        let inv_distance_cubed = inv_distance * inv_distance * inv_distance;
        let const_factor = -GRAVITY * (displacement) * inv_distance_cubed;
        new_acceleration += const_factor * masses[j];
    };
    return new_acceleration;
}

fn compute_velocity(i:u32, dt:f32, new_acceleration:vec2<f32>) -> vec2<f32> {
    let velocity = velocities[i];
    let old_acceleration = accelerations[i];
    let new_velocity = velocity + 0.5 * (old_acceleration + new_acceleration) * dt;
    return new_velocity;
}