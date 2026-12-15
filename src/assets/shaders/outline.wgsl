// The double outline an `Outlined` sprite wears: a light ring one art pixel
// round its body, then a dark ring one pixel round that, so it reads on a
// light backdrop and a dark one alike. Drawn on a quad behind the sprite,
// reaching a margin past its frame, on the sprite's own grid of art pixels.
//
// Only the body is ringed, not the dust and threads trailing off it: a body
// pixel is a dark, opaque one that belongs to a solid patch (an opening of
// the dark pixels by a 3 x 3 square), which thin trails and lone specks
// never fill.

// The mesh2d vertex stage's output. Locations 3 and 4 (tangents and vertex
// colors) are conditional and unused here.
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(5) @interpolate(flat) instance_index: u32,
}

struct Outline {
    // The inner ring's colour, its alpha how strongly it is drawn.
    light: vec4<f32>,
    // The outer ring's colour, likewise.
    dark: vec4<f32>,
    // The frame drawn, in texels of the sheet: xy its corner, zw its size.
    frame: vec4<f32>,
    // x: -1 while the sprite is drawn mirrored
    // y: the sprite's alpha
    // z: body luminance cutoff in sRGB, or negative for a solid silhouette
    // w: how many art pixels the quad reaches past the frame
    state: vec4<f32>,
}

@group(2) @binding(0)
var<uniform> outline: Outline;
@group(2) @binding(1)
var sheet: texture_2d<f32>;

// The window of art pixels read round the one drawn: 4 either side, enough
// for the outer ring (2) of a body pixel (1) found by its 3 x 3 core (1).
const REACH: i32 = 4;
const SIDE: i32 = 9;

// Whether the art pixel `at` of the frame is dark and opaque.
fn dark(at: vec2<i32>) -> bool {
    let size = vec2<i32>(outline.frame.zw);
    if any(at < vec2<i32>(0)) || any(at >= size) {
        return false;
    }
    let texel = textureLoad(sheet, vec2<i32>(outline.frame.xy) + at, 0);
    let luminance = dot(texel.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    return texel.a > 0.5 && pow(luminance, 1.0 / 2.2) < outline.state.z;
}

@fragment
fn fragment(input: VertexOutput) -> @location(0) vec4<f32> {
    let margin = outline.state.w;
    let cells = outline.frame.zw + vec2<f32>(2.0 * margin);
    let cell = min(floor(input.uv * cells), cells - vec2<f32>(1.0));
    var at = vec2<i32>(cell - vec2<f32>(margin));
    // The sprite is drawn mirrored when it faces the other way.
    if outline.state.x < 0.0 {
        at.x = i32(outline.frame.z) - 1 - at.x;
    }

    if outline.state.z < 0.0 {
        let alpha = textureLoad(sheet, vec2<i32>(outline.frame.xy) + at, 0).a;
        if outline.dark.a > 0.0 && alpha > 0.5 {
            for (var side = 0; side < 4; side += 1) {
                let way = select(vec2<i32>(0, side * 2 - 5), vec2<i32>(side * 2 - 1, 0), side < 2);
                let next = at + way;
                let outside = any(next < vec2<i32>(0)) || any(next >= vec2<i32>(outline.frame.zw));
                if outside || textureLoad(sheet, vec2<i32>(outline.frame.xy) + next, 0).a < 0.5 {
                    return vec4<f32>(outline.dark.rgb, outline.dark.a * outline.state.y);
                }
            }
        }
        return vec4<f32>(outline.light.rgb, outline.light.a * alpha * outline.state.y);
    }

    var window: array<bool, 81>;
    for (var y = 0; y < SIDE; y += 1) {
        for (var x = 0; x < SIDE; x += 1) {
            window[y * SIDE + x] = dark(at + vec2<i32>(x - REACH, y - REACH));
        }
    }
    // A core pixel is dark with all eight round it dark too.
    var core: array<bool, 81>;
    for (var y = 1; y < SIDE - 1; y += 1) {
        for (var x = 1; x < SIDE - 1; x += 1) {
            var solid = true;
            for (var dy = -1; dy <= 1; dy += 1) {
                for (var dx = -1; dx <= 1; dx += 1) {
                    solid = solid && window[(y + dy) * SIDE + x + dx];
                }
            }
            core[y * SIDE + x] = solid;
        }
    }
    // The body: every dark pixel touching a core one, within reach 2 of the
    // pixel drawn. How far, in steps along the grid, the nearest one lies.
    var nearest = 3;
    for (var y = REACH - 2; y <= REACH + 2; y += 1) {
        for (var x = REACH - 2; x <= REACH + 2; x += 1) {
            let steps = abs(x - REACH) + abs(y - REACH);
            if steps >= nearest || !window[y * SIDE + x] {
                continue;
            }
            var touches = false;
            for (var dy = -1; dy <= 1; dy += 1) {
                for (var dx = -1; dx <= 1; dx += 1) {
                    touches = touches || core[(y + dy) * SIDE + x + dx];
                }
            }
            if touches {
                nearest = steps;
            }
        }
    }

    var ring: vec4<f32>;
    if nearest == 1 {
        ring = outline.light;
    } else if nearest == 2 {
        ring = outline.dark;
    } else {
        discard;
    }
    return vec4<f32>(ring.rgb, ring.a * outline.state.y);
}
