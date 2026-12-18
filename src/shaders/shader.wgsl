struct GpuUniform {
    aspect_ratio: f32,
}
@group(0)@binding(0)
var<uniform> gpu_data:GpuUniform;

struct Vertex {
    @location(0) position: vec3<f32>,
    @location(1) color:vec3<f32>,

}

struct VertexOut {
    @builtin(position) position:vec4<f32>,
    @location(0) color:vec3<f32>,
    @location(1) local_position:vec2<f32>,
}


@vertex
fn vs_main(vertex: Vertex) -> VertexOut {
    let aspect_ratio = gpu_data.aspect_ratio;
    let position = vec2<f32>(vertex.position.x*aspect_ratio, vertex.position.y);
    var out:VertexOut;
    out.position = vec4<f32>(vertex.position,1.0);
    out.color = vertex.color;
    out.local_position = position;
    return out;
}

@fragment
fn fs_main(frag_in: VertexOut) -> @location(0) vec4<f32> {
    let pos = frag_in.local_position;
    if (dot(pos,pos) > 1.0) { //x^2+y^2 > 1^2
        discard;
    }
    return vec4<f32>(frag_in.color,1.0);
}