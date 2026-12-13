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
    settings: vec4<f32>,
    alive_tint: vec4<f32>,
    ash_tint: vec4<f32>,
}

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
    let uv = (pixel + 0.5) * 2.0 / (material.settings.x * vec2<f32>(textureDimensions(mask)));
    let life = textureSample(mask, mask_sampler, uv).r;
    let edge = 0.16 + 0.65 * noise(pixel / 13.0) + 0.08 * hash(pixel);
    let green = textureSample(alive_tex, alive_sampler, input.uv) * material.alive_tint;
    let grey = textureSample(ash_tex, ash_sampler, input.uv) * material.ash_tint;
    var color = select(grey, green, life >= edge);
    if (material.settings.y > 0.5) {
        let grain = hash(floor(pixel / vec2<f32>(3.0, 2.0)));
        color = vec4<f32>(color.rgb * (0.83 + 0.20 * grain + 0.12 * step(0.94, hash(pixel))), color.a);
    }
    return vec4<f32>(color.rgb, color.a * material.settings.z);
}
