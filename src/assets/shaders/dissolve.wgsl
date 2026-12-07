// A body eaten away from the wound: the art pixels nearest where the blow
// went in go first, and the eating spreads out from there over the rest of
// it, ragged rather than a clean ring, with the edge burning as it goes.
// Drawn on a quad laid over the body, on the body's own grid of art pixels,
// so what is left of it reads as the sprite it was.

// The mesh2d vertex stage's output. Locations 3 and 4 (tangents and vertex
// colors) are conditional and unused here.
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(5) @interpolate(flat) instance_index: u32,
}

struct Dissolve {
    // The colour the edge burns as it eats, and in w how much of it is taken.
    edge: vec4<f32>,
    // The frame of the sheet the body is drawn from: xy its corner, zw its
    // size, both from 0 to 1 across the sheet.
    frame: vec4<f32>,
    // x: how far it has been eaten, 0 to 1
    // y: how wide the burning edge is, in the same measure
    // z: -1 while the body is drawn mirrored
    // w: this body's seed, so two never come apart alike
    state: vec4<f32>,
    // xy: the frame's size in art pixels; zw: the wound, across the frame
    // and down it from 0 to 1.
    grid: vec4<f32>,
}

@group(2) @binding(0)
var<uniform> dissolve: Dissolve;
@group(2) @binding(1)
var sheet: texture_2d<f32>;
@group(2) @binding(2)
var sheet_sampler: sampler;

fn hash(at: vec2<f32>) -> f32 {
    return fract(sin(dot(at, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

// Smooth noise between hashed grid points.
fn noise(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let within = fract(at);
    let blend = within * within * (3.0 - 2.0 * within);
    return mix(
        mix(hash(cell), hash(cell + vec2<f32>(1.0, 0.0)), blend.x),
        mix(hash(cell + vec2<f32>(0.0, 1.0)), hash(cell + vec2<f32>(1.0, 1.0)), blend.x),
        blend.y,
    );
}

// How far the edge wanders either side of the plain distance out from the
// wound: enough to be ragged, little enough that it still reads as spreading
// from the wound, and even about it so the eating neither waits at the start
// nor leaves scraps at the end.
const ROUGHNESS: f32 = 0.3;
// How large the roughness runs, in art pixels.
const ROUGH_SCALE: f32 = 0.34;

@fragment
fn fragment(input: VertexOutput) -> @location(0) vec4<f32> {
    let cells = dissolve.grid.xy;
    let cell = min(floor(input.uv * cells), cells - vec2<f32>(1.0));
    // The middle of the art pixel this falls in, across the frame and down
    // it: everything is decided once per art pixel, never per screen pixel.
    let at = (cell + vec2<f32>(0.5)) / cells;
    // The body is sampled mirrored when it is drawn facing the other way,
    // but the wound stays where the blow landed.
    var local = at;
    if dissolve.state.z < 0.0 {
        local.x = 1.0 - local.x;
    }
    let body = textureSample(sheet, sheet_sampler, dissolve.frame.xy + local * dissolve.frame.zw);
    if body.a < 0.004 {
        discard;
    }

    let wound = dissolve.grid.zw;
    // Out from the wound, as a share of its reach to the furthest corner, so
    // a body takes as long to go whichever side it was struck on. Measured
    // in art pixels, so a frame wider than it is tall is not stretched.
    let furthest = vec2<f32>(
        select(0.0, 1.0, wound.x < 0.5),
        select(0.0, 1.0, wound.y < 0.5),
    );
    let reach = max(length((furthest - wound) * cells), 1.0);
    let out = length((at - wound) * cells) / reach;
    let rough = noise(cell * ROUGH_SCALE + vec2<f32>(dissolve.state.w * 53.0));
    let goes_at = clamp(out + (rough - 0.5) * ROUGHNESS, 0.0, 1.0);

    let eaten = dissolve.state.x;
    if goes_at < eaten {
        discard;
    }
    // What is about to go burns, hottest at the edge itself.
    let width = max(dissolve.state.y, 0.0001);
    let burning = 1.0 - clamp((goes_at - eaten) / width, 0.0, 1.0);
    let color = mix(body.rgb, dissolve.edge.rgb, burning * dissolve.edge.w);
    return vec4<f32>(color, body.a);
}
