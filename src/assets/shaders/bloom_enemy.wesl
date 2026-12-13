import bevy_sprite_render::{
    mesh2d::vertex_output::VertexOutput,
    sprite_mesh::functions::sample_final_color,
};

@group(2) @binding(20) var<uniform> cell_size: f32;
@group(2) @binding(21) var bloom_mask: texture_2d<f32>;
@group(2) @binding(22) var bloom_sampler: sampler;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let color = sample_final_color(mesh.uv, mesh.instance_index);
    let uv = mesh.world_position.xy / (cell_size * vec2<f32>(textureDimensions(bloom_mask)));
    let life = textureSample(bloom_mask, bloom_sampler, uv).r;
    let grey = dot(color.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    return vec4<f32>(mix(vec3<f32>(grey), color.rgb, smoothstep(0.35, 0.65, life)), color.a);
}
