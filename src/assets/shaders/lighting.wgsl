// The room's light, laid over the drawn picture (`src/game/lighting/`).
//
// Every pixel is drawn in its chapter's mood and lit by the lights reaching
// it. The light is worked out on the art's pixel grid and each falloff is cut
// into bands, so it falls in whole pixels and flat rings as pixel art would.
// The alpha the picture was drawn with tells the room (1) from its backdrop
// (0): the backdrop takes the mood's own colour, a share of the lights and
// the shade the platforms cast on it; the room takes the lights in full, cut
// by the platforms, and a dark patch under every body on the floor. A bright,
// saturated pixel gives its own light and keeps its colour in the dark.
// Last, the whole picture is graded and its corners darkened.

// The full-screen triangle's output, redeclared rather than imported.
struct FullscreenVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

const MAX_LIGHTS: u32 = 40u;
const MAX_OCCLUDERS: u32 = 64u;
const MAX_CASTERS: u32 = 24u;
const TAU: f32 = 6.2831853;
// How long a beam of light takes to breathe in and out, in seconds.
// What is at least this bright, and wholly so, shows by the hint of the edges.
const HINTED: vec2<f32> = vec2<f32>(0.6, 0.8);
const BEAM_BREATH_S: f32 = 8.0;

struct Lighting {
    // The world rectangle in view: bottom-left corner, then size.
    view: vec4<f32>,
    // x: how much of the light is laid on, y: world units per art pixel,
    // z: bands of a falloff, w: time in seconds.
    settings: vec4<f32>,
    ambient: vec4<f32>,
    // rgb: the backdrop's colour, w: the share of the lights it takes.
    backdrop: vec4<f32>,
    // x: brightness, y: saturation, z: softness, w: gain.
    emissive: vec4<f32>,
    // xy: offset of a platform's shade on the backdrop, z: reach, w: strength.
    shade: vec4<f32>,
    // x: half width, y: depth into the floor, z: strength, w: unused here.
    contact: vec4<f32>,
    // The backdrop's own grade. x: saturation, y: contrast, z: pivot.
    backdrop_grade: vec4<f32>,
    // x: saturation, y: contrast, z: tint strength, w: vignette.
    grade: vec4<f32>,
    tint: vec4<f32>,
    // x: lights, y: platforms, z: bodies.
    hint: vec4<f32>,
    hinted: vec4<f32>,
    counts: vec4<u32>,
    lights: array<vec4<f32>, 120>,
    occluders: array<vec4<f32>, 64>,
    casters: array<vec4<f32>, 24>,
}

@group(0) @binding(0)
var<uniform> lighting: Lighting;
@group(0) @binding(1)
var screen_texture: texture_2d<f32>;
@group(0) @binding(2)
var texture_sampler: sampler;
// The light worked out once per art pixel by `light`: what reaches the room
// (rgb) with the shadow the bodies cast on the floor (a), and what reaches
// the backdrop (rgb).
@group(0) @binding(3)
var room_light_texture: texture_2d<f32>;
@group(0) @binding(4)
var backdrop_light_texture: texture_2d<f32>;

// The art pixel the light grid starts at: one before the view's first, so a
// camera between pixels still finds its own.
fn grid_origin() -> vec2<f32> {
    return floor(lighting.view.xy / lighting.settings.y) - 1.0;
}

fn luminance(color: vec3<f32>) -> f32 {
    return dot(color, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// Where the segment from `start` to `to` enters the box (left, bottom, right,
// top), as a share of its length, or 2 when it misses it.
fn enters(start: vec2<f32>, to: vec2<f32>, box: vec4<f32>) -> f32 {
    let direction = to - start;
    let inverse = 1.0 / select(direction, vec2<f32>(1e-6), abs(direction) < vec2<f32>(1e-6));
    let low = (box.xy - start) * inverse;
    let high = (box.zw - start) * inverse;
    let near = min(low, high);
    let far = max(low, high);
    let enter = max(near.x, near.y);
    let leave = min(far.x, far.y);
    if leave < max(enter, 0.0) || enter > 1.0 {
        return 2.0;
    }
    return max(enter, 0.0);
}

// Whether the light at `source` reaches `at`: no platform stands between
// them. A pixel inside a platform is lit on the faces turned to the light,
// a few art pixels deep.
fn reaches(at: vec2<f32>, source: vec2<f32>, pixel: f32) -> f32 {
    let count = min(lighting.counts.y, MAX_OCCLUDERS);
    for(var index = 0u; index < count; index += 1u) {
        let box = lighting.occluders[index];
        let inside = all(at > box.xy) && all(at < box.zw);
        if inside {
            // How deep into the platform, along the way to the light.
            let leaves = 1.0 - enters(source, at, box);
            if leaves * length(source - at) > 2.5 * pixel {
                return 0.0;
            }
            continue;
        }
        if enters(at, source, box) < 1.0 {
            return 0.0;
        }
    }
    return 1.0;
}

// How much light is left at a point it had to sink into the platforms to
// reach. Platforms built of several boxes are one body to it, so the boxes'
// shares of the way add up. Nothing of it comes out on the other side.
fn soaks(at: vec2<f32>, source: vec2<f32>, pixel: f32, depth: f32) -> f32 {
    let count = min(lighting.counts.y, MAX_OCCLUDERS);
    let way = source - at;
    let inverse = 1.0 / select(way, vec2<f32>(1e-6), abs(way) < vec2<f32>(1e-6));
    var within = false;
    var through = 0.0;
    for(var index = 0u; index < count; index += 1u) {
        let box = lighting.occluders[index];
        within = within || (all(at > box.xy) && all(at < box.zw));
        let low = (box.xy - at) * inverse;
        let high = (box.zw - at) * inverse;
        let near = min(low, high);
        let far = max(low, high);
        let enter = max(max(near.x, near.y), 0.0);
        let leave = min(min(far.x, far.y), 1.0);
        through += max(leave - enter, 0.0);
    }
    through *= length(way);
    if through <= 0.5 * pixel {
        return 1.0;
    }
    return select(0.0, banded(max(1.0 - through / depth, 0.0)), within);
}

fn distance_to_box(at: vec2<f32>, box: vec4<f32>) -> f32 {
    let outside = max(max(box.xy - at, at - box.zw), vec2<f32>(0.0));
    return length(outside);
}

fn banded(value: f32) -> f32 {
    let bands = lighting.settings.z;
    return ceil(value * bands - 0.25) / bands;
}

// One art pixel of the light grid: the lights reaching it, cut by the
// platforms, the shade the platforms cast on the backdrop and the bodies'
// shadows on the floor.
struct LightOutput {
    @location(0) room: vec4<f32>,
    @location(1) backdrop: vec4<f32>,
}

@fragment
fn light(in: FullscreenVertexOutput) -> LightOutput {
    var out: LightOutput;
    if lighting.settings.x <= 0.0 {
        return out;
    }
    let pixel = lighting.settings.y;
    let time = lighting.settings.w;
    let at = (grid_origin() + floor(in.position.xy) + 0.5) * pixel;

    var room_light = lighting.ambient.rgb;
    var backdrop_light = lighting.backdrop.rgb;

    let lights = min(lighting.counts.x, MAX_LIGHTS);
    for(var index = 0u; index < lights; index += 1u) {
        let place = lighting.lights[index * 3u];
        let look = lighting.lights[index * 3u + 1u];
        let shape = lighting.lights[index * 3u + 2u];
        let color = look.rgb * place.w;
        var falloff = 0.0;
        var source = place.xy;
        if shape.z > 0.0 {
            // A beam: a band `shape.z` wide running down `shape.xy`.
            let length_along = length(shape.xy);
            let along_dir = shape.xy / max(length_along, 1e-4);
            let offset = at - place.xy;
            let along = dot(offset, along_dir);
            let across = abs(offset.x * along_dir.y - offset.y * along_dir.x);
            if along < 0.0 || along > length_along || across > shape.z * 0.5 {
                continue;
            }
            let edge = 1.0 - smoothstep(shape.z * 0.3, shape.z * 0.5, across);
            // A beam breathes slowly, each at its own phase.
            let breath = 0.85 + 0.15 * sin(time * TAU / BEAM_BREATH_S + place.x * 0.01);
            falloff = edge * (1.0 - along / length_along) * breath;
            source = at - along_dir * along;
        } else {
            // A point, or the nearest point of a line.
            let segment = shape.xy;
            let reach = dot(segment, segment);
            var nearest = place.xy;
            if reach > 0.0 {
                nearest = place.xy + segment * clamp(dot(at - place.xy, segment) / reach, 0.0, 1.0);
            }
            let distance = length(at - nearest);
            if distance >= place.z {
                continue;
            }
            let fall = 1.0 - distance / place.z;
            // One the backdrop takes more than whole is a swell of light far
            // behind the room, too wide for its bands to pass for art.
            falloff = select(banded(fall * fall), fall * fall, shape.w > 1.0);
            if shape.z < 0.0 {
                // Aimed: only to the right of the way its line runs, softly
                // out to the cosine `-shape.z`.
                let aim = normalize(vec2<f32>(segment.y, -segment.x));
                let facing = dot(at - nearest, aim) / max(distance, 1e-3);
                falloff = banded(fall * smoothstep(-shape.z, mix(1.0, -shape.z, 0.36), facing));
            }
            source = nearest;
        }
        if falloff <= 0.0 {
            continue;
        }
        let backdrop_share = select(lighting.backdrop.w, shape.w, shape.w >= 0.0);
        // The platforms cut it from the room and the backdrop alike, so no
        // light crosses a wall and the backdrop behind a platform stands in
        // its shadow.
        var seen = 1.0;
        if look.w > 0.5 {
            seen = reaches(at, source, pixel);
        } else if look.w < 0.0 {
            seen = soaks(at, source, pixel, -look.w);
        }
        backdrop_light += color * falloff * backdrop_share * seen;
        room_light += color * falloff * seen;
    }

    // The bodies' shadows on the floor under them.
    let casters = min(lighting.counts.z, MAX_CASTERS);
    var shadow = 0.0;
    for(var index = 0u; index < casters; index += 1u) {
        let caster = lighting.casters[index];
        let across = (at.x - caster.x) / caster.z;
        let down = (caster.y - at.y) / lighting.contact.y;
        if abs(across) < 1.0 && down > -0.05 && down < 1.0 {
            let depth = 1.0 - max(down, 0.0);
            let spread = 1.0 - across * across;
            shadow = max(shadow, banded(spread * depth) * caster.w * lighting.contact.z);
        }
    }

    // The platforms' shade on the backdrop behind them.
    let platforms = min(lighting.counts.y, MAX_OCCLUDERS);
    var shade = 0.0;
    for(var index = 0u; index < platforms; index += 1u) {
        let box = lighting.occluders[index] + vec4<f32>(lighting.shade.xy, lighting.shade.xy);
        let near = 1.0 - clamp(distance_to_box(at, box) / lighting.shade.z, 0.0, 1.0);
        shade = max(shade, smoothstep(0.0, 1.0, near) * near);
    }
    backdrop_light *= 1.0 - shade * lighting.shade.w;

    out.room = vec4<f32>(room_light, shadow);
    out.backdrop = vec4<f32>(backdrop_light, 1.0);
    return out;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let drawn = textureSample(screen_texture, texture_sampler, in.uv);
    let strength = lighting.settings.x;
    if strength <= 0.0 {
        return vec4<f32>(drawn.rgb, 1.0);
    }
    let pixel = lighting.settings.y;
    let world = lighting.view.xy + vec2<f32>(in.uv.x, 1.0 - in.uv.y) * lighting.view.zw;
    // The art pixel this screen pixel falls in, and its light.
    let size = vec2<i32>(textureDimensions(room_light_texture)) - 1;
    let cell = clamp(vec2<i32>(floor(world / pixel) - grid_origin()), vec2<i32>(0), size);
    let room_lit = textureLoad(room_light_texture, cell, 0);
    let backdrop_light = textureLoad(backdrop_light_texture, cell, 0).rgb;
    let room_light = room_lit.rgb;
    let shadow = room_lit.a;
    let room = clamp(drawn.a, 0.0, 1.0);
    // The backdrop is drawn in first: dulled and its tones gathered into a
    // narrow band, so the room alone has the full range and reads against it.
    let drawn_grey = luminance(drawn.rgb);
    var faded = mix(vec3<f32>(drawn_grey), drawn.rgb, lighting.backdrop_grade.x);
    faded = max(
            (faded - lighting.backdrop_grade.z) * lighting.backdrop_grade.y
            + lighting.backdrop_grade.z,
            vec3<f32>(0.0),
        );
    let scene = vec4<f32>(mix(faded, drawn.rgb, room), drawn.a);

    // A bright, saturated pixel keeps its own light.
    let brightest = max(scene.r, max(scene.g, scene.b));
    let dullest = min(scene.r, min(scene.g, scene.b));
    let saturation = (brightest - dullest) / max(brightest, 1e-4);
    let soft = lighting.emissive.z;
    let glowing = smoothstep(lighting.emissive.x, lighting.emissive.x + soft, brightest)
        * smoothstep(lighting.emissive.y, lighting.emissive.y + soft, saturation);
    let own = max(glowing, smoothstep(1.0, 1.3, brightest));

    // The middle of the art's pixel, so the hint falls in whole ones too.
    let near = 1.0 - min(
            length(floor(world / pixel) * pixel - lighting.hinted.xy)
            / max(lighting.hinted.z, 1e-3),
            1.0,
        );
    let hint = lighting.hint.rgb * (lighting.hint.a + lighting.hinted.w * near * near)
        * smoothstep(HINTED.x, HINTED.y, drawn_grey);
    let light = mix(backdrop_light, room_light + hint, room);
    let lit_light = mix(light, max(light, vec3<f32>(lighting.emissive.w)), own);
    // A body's shadow darkens the floor under it, its glowing trim too.
    var color = scene.rgb * lit_light * (1.0 - shadow * room);

    // The grade: saturation, contrast about the middle grey, and a tint.
    let grey = luminance(color);
    color = mix(vec3<f32>(grey), color, lighting.grade.x);
    color = (color - 0.18) * lighting.grade.y + 0.18;
    color = max(color, vec3<f32>(0.0));
    color = mix(color, color * (lighting.tint.rgb * 2.0), lighting.grade.z);
    // The corners darken.
    let from_middle = (in.uv - 0.5) * vec2<f32>(1.0, 0.75);
    let vignette = 1.0 - lighting.grade.w * smoothstep(0.2, 0.75, length(from_middle) * 1.25);
    color *= vignette;

    return vec4<f32>(mix(scene.rgb, color, strength), 1.0);
}
