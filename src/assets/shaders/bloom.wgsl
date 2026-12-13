// Only scenery uses this material. Its palette changes on a fixed world grid,
// even when the scenery beneath the grid is moving with parallax.
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(5) @interpolate(flat) instance_index: u32,
}

struct Bloom {
    cell_size: f32,
    opacity: f32,
    texture_scale: vec2<f32>,
    wind: vec4<f32>,
}

struct Globals {
    time: f32,
    delta_time: f32,
    frame_count: u32,
}

@group(0) @binding(1) var<uniform> globals: Globals;

@group(2) @binding(0) var<uniform> material: Bloom;
@group(2) @binding(1) var alive_tex: texture_2d<f32>;
@group(2) @binding(2) var alive_sampler: sampler;
@group(2) @binding(3) var ash_tex: texture_2d<f32>;
@group(2) @binding(4) var ash_sampler: sampler;
@group(2) @binding(5) var mask: texture_2d<f32>;
@group(2) @binding(6) var mask_sampler: sampler;

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(vec3<f32>(p.xyx) * 0.1031);
    let r = q + dot(q, q.yzx + 33.33);
    return fract((r.x + r.y) * r.z);
}

fn noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let offset = fract(p);
    let blend = offset * offset * (3.0 - 2.0 * offset);
    return mix(
        mix(hash(cell), hash(cell + vec2<f32>(1.0, 0.0)), blend.x),
        mix(hash(cell + vec2<f32>(0.0, 1.0)), hash(cell + 1.0), blend.x),
        blend.y,
    );
}

@fragment
fn fragment(input: VertexOutput) -> @location(0) vec4<f32> {
    let pixel = floor(input.world_position.xy / 2.0);
    let mask_uv = (pixel + 0.5) * 2.0 / (material.cell_size * vec2<f32>(textureDimensions(mask)));
    let life = textureSample(mask, mask_sampler, mask_uv).r;
    let edge = 0.16 + 0.65 * noise(pixel / 13.0) + 0.08 * hash(pixel);
    let tiled = input.world_position.xy * vec2<f32>(1.0, -1.0) * material.texture_scale;
    var uv = select(input.uv, tiled, material.texture_scale > vec2<f32>(0.0));
    // The trunk bends progressively above its roots. A faster ripple stays in
    // the crown, with the same prevailing gust the ground plants catch.
    if (material.wind.x > 0.0) {
        let height = 1.0 - input.uv.y;
        let phase = globals.time * 1.8 - input.world_position.x / (16.0 * material.cell_size);
        let gust = sin(phase) * material.wind.x;
        let flutter = sin(phase * 2.2 + input.uv.x * 7.0) * material.wind.y;
        uv.x -= height * height * gust + smoothstep(0.45, 0.95, height) * flutter;
    }
    let green = textureSample(alive_tex, alive_sampler, uv);
    let grey = textureSample(ash_tex, ash_sampler, uv);
    let color = select(grey, green, life >= edge);
    return vec4<f32>(color.rgb, color.a * material.opacity);
}
