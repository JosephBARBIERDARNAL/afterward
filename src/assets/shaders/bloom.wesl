// The Bloom's scenery, drawn as ash or alive pixel by pixel. The ground and
// what stands in the room wake by the room's mask: its red channel says how
// much of a cell is alive, its green how freshly it woke. The backdrop wakes
// with the clear alone, a front spreading from where it began. Both change on
// the art's own pixels, on a fixed world grid, even when the scenery beneath
// moves with parallax.
//
// Waking is a moment to watch rather than a switch: each pixel of fresh
// ground takes its turn, the deep ones first so turf rises from the soil, and
// a pale green light runs through what has just woken and dies away. Along
// the border with the ash still asleep, sprouts speckle the grey.
//
// A layer of the backdrop may play frames (`layer_frames.wesl`). Its ash and
// alive images are laid out alike, so the frame and the region picked hold for
// both, and whether a pixel wakes is decided where it is drawn, not on the
// art: a shape moving across the front wakes as it crosses, as a still one.
import package::shaders::layer_frames::frame_uv;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @interpolate(flat)
    @location(5) instance_index: u32,
}

struct Bloom {
    cell_size: f32,
    opacity: f32,
    texture_scale: vec2<f32>,
    wind: vec4<f32>,
    // x: what is drawn (0 scenery, 1 ground, 2 turf, 3 sky), y: the share of
    // the texture's height shown from its top, z: world units to an art pixel,
    // w: for a layer playing frames, how many one stride takes.
    effect: vec4<f32>,
    // The sky's front: where from, how far, how wide its fresh band.
    spread: vec4<f32>,
    // For a layer playing frames, as `frame_uv` takes them (none: still).
    frames: vec4<f32>,
    region: vec4<f32>,
}

struct Globals {
    time: f32,
    delta_time: f32,
    frame_count: u32,
}

@group(0) @binding(1)
var<uniform> globals: Globals;

@group(2) @binding(0)
var<uniform> material: Bloom;
@group(2) @binding(1)
var alive_tex: texture_2d<f32>;
@group(2) @binding(2)
var alive_sampler: sampler;
@group(2) @binding(3)
var ash_tex: texture_2d<f32>;
@group(2) @binding(4)
var ash_sampler: sampler;
@group(2) @binding(5)
var mask: texture_2d<f32>;
@group(2) @binding(6)
var mask_sampler: sampler;

const SAP: vec3<f32> = vec3<f32>(0.80, 0.95, 0.62);
const SPROUT: vec3<f32> = vec3<f32>(0.45, 0.66, 0.30);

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
    let kind = material.effect.x;
    let art_px = max(material.effect.z, 0.5);
    let pixel = floor(input.world_position.xy / art_px);
    let snapped = (pixel + 0.5) * art_px;
    let tiled = input.world_position.xy * vec2<f32>(1.0, -1.0) * material.texture_scale;
    var uv = select(input.uv, tiled, material.texture_scale > vec2<f32>(0.0));
    if material.texture_scale.y <= 0.0 {
        uv.y = input.uv.y * material.effect.y;
    }
    // The trunk bends progressively above its roots. A faster ripple stays in
    // the crown, with the same prevailing gust the ground plants catch.
    if material.wind.x > 0.0 {
        let height = 1.0 - input.uv.y;
        let phase = globals.time * 1.8 - input.world_position.x / (16.0 * material.cell_size);
        let gust = sin(phase) * material.wind.x;
        let flutter = sin(phase * 2.2 + input.uv.x * 7.0) * material.wind.y;
        uv.x -= height * height * gust + smoothstep(0.45, 0.95, height) * flutter;
    }
    var shown = 1.0;
    if material.frames.x > 0.0 {
        let framed = frame_uv(
                uv,
                globals.time,
                material.frames,
                material.region,
                material.effect.w,
            );
        uv = framed.xy;
        shown = framed.z;
    }
    let green = textureSample(alive_tex, alive_sampler, uv);
    let grey = textureSample(ash_tex, ash_sampler, uv);

    var life = 0.0;
    var fresh = 0.0;
    var edge = 0.16 + 0.65 * noise(pixel / 13.0) + 0.08 * hash(pixel);
    if kind > 2.5 {
        // The sky: woken behind the front, freshest just behind it.
        let reach = material.spread.z;
        let band = material.spread.w;
        let behind = reach - distance(snapped, material.spread.xy);
        life = select(0.0, 1.0, reach >= 0.0 && behind > 0.0);
        fresh = select(0.0, 1.0 - clamp(behind / band, 0.0, 1.0), life > 0.0);
        edge = 0.5;
    } else {
        let mask_uv = snapped / (material.cell_size * vec2<f32>(textureDimensions(mask)));
        let cell = textureSampleLevel(mask, mask_sampler, mask_uv, 0.0);
        life = cell.r;
        fresh = cell.g;
    }

    // Each woken pixel waits its turn while the ground is fresh: scattered,
    // or for turf from the soil up, so the blades rise.
    let order = hash(pixel * 1.37 + 11.0);
    var wait = order * 0.45;
    if kind > 1.5 && kind < 2.5 {
        wait = 0.15 * order + 0.4 * (1.0 - uv.y / max(material.effect.y, 0.01));
    } else if kind > 2.5 {
        // The sky wakes in drifts, not grains.
        wait = 0.75 * noise(pixel / 5.0) + 0.15 * order;
    }
    let woken = life >= edge && (1.0 - fresh) >= wait;
    var color = select(grey, green, woken);

    if woken && fresh > 0.0 {
        // Sap running through what just woke, brightest as it turns.
        // Each pixel flashes the pale green of new growth as it turns.
        let since = (1.0 - fresh) - wait;
        let flash = 1.0 - smoothstep(0.0, 0.18, since);
        let strength = select(0.6, 0.25, kind > 2.5);
        color = vec4<f32>(mix(color.rgb, SAP, flash * strength), color.a);
    } else if life < edge && life > 0.0 && life >= edge - 0.12 && kind < 2.5 {
        // Along the border, the first sprouts in the ash.
        if hash(pixel * 2.1 + 3.0) < 0.22 {
            color = vec4<f32>(mix(color.rgb, SPROUT, 0.55), color.a);
        }
    }
    return vec4<f32>(color.rgb, color.a * shown * material.opacity);
}
