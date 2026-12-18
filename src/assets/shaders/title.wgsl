// The light over the scene the main menu stands over, laid on the chapter's
// skyline as it pans by: morning light behind it, shade gathered on the
// right for the menu, fog drifting through the streets, snow and dark
// corners. The rooftop and the hero (`title.rs`) stand on it.
//
// It is pixel art on the skyline's own grid: the window is cut into the
// pixels of a 16:9 frame `GRID_ROWS` tall, each painted one colour, and
// what the light would grade smoothly is stepped and dithered (a 4 by 4
// Bayer matrix), as the skyline's own sun is.
//
// The picture is laid out in units of the frame's height, the origin at the
// window's middle and y upwards. It is drawn premultiplied: light only adds
// to the skyline under it, while shade and fog cover it.

struct UiVertexOutput {
    @location(0) uv: vec2<f32>,
    @location(1) border_widths: vec4<f32>,
    @location(2) border_radius_x: vec4<f32>,
    @location(3) border_radius_y: vec4<f32>,
    @interpolate(flat)
    @location(4) size: vec2<f32>,
    @builtin(position) position: vec4<f32>,
}

struct Globals {
    time: f32,
    delta_time: f32,
    frame_count: u32,
}

@group(0) @binding(1)
var<uniform> globals: Globals;

struct Title {
    // x: when a button woke the screen, on the globals' clock; far ahead
    // while it waits. y, z and w are unused here.
    woke: vec4<f32>,
}

@group(1) @binding(0)
var<uniform> title: Title;

// The frame's height in pixels of the grid: `GRID_ROWS` of `title.rs`.
const GRID_ROWS: f32 = 270.0;
// How many steps each channel is graded in, and the alpha.
const COLOUR_STEPS: f32 = 20.0;
const ALPHA_STEPS: f32 = 10.0;

// ---------------------------------------------------------------- noise

fn hash12(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn hash22(p: vec2<f32>) -> vec2<f32> {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.xx + p3.yz) * p3.zy);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash12(i);
    let b = hash12(i + vec2<f32>(1.0, 0.0));
    let c = hash12(i + vec2<f32>(0.0, 1.0));
    let d = hash12(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var sum = 0.0;
    var amplitude = 0.5;
    for(var i = 0; i < 5; i++) {
        sum += amplitude * noise(p);
        p = mat2x2<f32>(
                1.6, 1.2,
                -1.2, 1.6,
            ) * p + vec2<f32>(3.1, 1.7);
        amplitude *= 0.5;
    }
    return sum;
}

// The colours are picked as they show on screen; the target takes linear
// light.
fn lin(c: vec3<f32>) -> vec3<f32> {
    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(2.2));
}

fn hex(r: f32, g: f32, b: f32) -> vec3<f32> {
    return vec3<f32>(r, g, b) / 255.0;
}

fn motes(
    p: vec2<f32>,
    t: f32,
    cell: f32,
    drift: vec2<f32>,
    chance: f32,
    size: f32,
    seed: f32,
) -> f32 {
    let moved = p - drift * t;
    let id = floor(moved / cell);
    var sum = 0.0;
    for(var j = -1; j <= 1; j++) {
        for(var i = -1; i <= 1; i++) {
            let c = id + vec2<f32>(f32(i), f32(j));
            let h = hash12(c + seed);
            if h > chance {
                continue;
            }
            let jitter = hash22(c + seed * 1.3);
            let wobble = vec2<f32>(sin(t * 0.7 + h * 40.0), cos(t * 0.5 + h * 31.0)) * cell * 0.15;
            let center = (c + jitter) * cell + wobble;
            let dist = length(moved - center);
            let twinkle = 0.5 + 0.5 * sin(t * (1.0 + 2.0 * jitter.x) + h * 60.0);
            sum += exp(-dist * dist / (size * size)) * (0.4 + 0.6 * twinkle);
        }
    }
    return sum;
}

// Lays colour `c` (as on screen), `a` opaque, over what is drawn.
fn over(acc: vec4<f32>, c: vec3<f32>, a: f32) -> vec4<f32> {
    return vec4<f32>(lin(c) * a + acc.rgb * (1.0 - a), a + acc.a * (1.0 - a));
}

// Adds light (as on screen) to what is drawn.
fn glow(acc: vec4<f32>, c: vec3<f32>) -> vec4<f32> {
    return vec4<f32>(acc.rgb + lin(c), acc.a);
}

// The 4 by 4 Bayer threshold of a grid pixel, from 0 to 1.
fn bayer(cell: vec2<f32>) -> f32 {
    let c = vec2<u32>(vec2<i32>(floor(cell)) & vec2<i32>(3));
    var m = array<f32, 16>(
            0.0,
            8.0,
            2.0,
            10.0,
            12.0,
            4.0,
            14.0,
            6.0,
            3.0,
            11.0,
            1.0,
            9.0,
            15.0,
            7.0,
            13.0,
            5.0,
        );
    return (m[c.y * 4u + c.x] + 0.5) / 16.0;
}

fn step_to(x: f32, steps: f32, threshold: f32) -> f32 {
    return clamp(floor(x * steps + threshold) / steps, 0.0, 1.0);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let size = in.size;
    // The frame: 16:9, as wide as the window allows.
    let frame_w = min(size.x, size.y * 16.0 / 9.0);
    let unit = frame_w * 9.0 / 16.0 / GRID_ROWS;
    // The grid pixel this is in, counted from the window's middle, and its
    // centre in units of the frame's height.
    let from_middle = in.uv * size - size * 0.5;
    let cell = floor(from_middle / unit);
    let p = vec2<f32>(cell.x + 0.5, -(cell.y + 0.5)) / GRID_ROWS;
    let aspect = size.x / (unit * GRID_ROWS);
    let frame = min(aspect, 16.0 / 9.0);
    // The clock steps too, at the skyline's pace, so nothing slides by less
    // than a pixel between frames.
    let t = floor(globals.time * 12.0) / 12.0;

    var acc = vec4<f32>(0.0);

    // The morning: warm light spreading from behind the towers, in a few
    // slow beams, which swells a little as the screen wakes.
    let woken = smoothstep(0.0, 1.5, t - title.woke.x);
    let from_sun = p - vec2<f32>(0.12, 0.06);
    let reach = length(from_sun * vec2<f32>(0.7, 1.0));
    let turn = atan2(from_sun.y, from_sun.x);
    let beams = 0.7 + 0.3 * noise(vec2<f32>(turn * 7.0 + t * 0.03, t * 0.05));
    acc = glow(
            acc,
            hex(255.0, 206.0, 150.0) * exp(-reach * 4.2) * beams * (0.16 + 0.06 * woken)
            * smoothstep(-0.2, 0.1, p.y),
        );

    // Shade gathered on the right, for the menu's pale letters to stand on.
    let shade = smoothstep(0.1, 0.62, p.x / frame + 0.12)
        * (1.0 - 0.45 * smoothstep(0.1, 0.5, p.y));
    acc = over(acc, hex(16.0, 24.0, 32.0), shade * 0.72);

    // Fog drifting through the streets far below.
    let mist = fbm(vec2<f32>(p.x * 2.0 - t * 0.012, p.y * 6.0));
    let low = smoothstep(-0.05, -0.45, p.y);
    acc = over(
            acc,
            hex(150.0, 164.0, 164.0) * (0.8 + 0.3 * mist),
            low * smoothstep(0.4, 0.8, mist) * 0.3,
        );

    // The streets fall into shade at the very bottom, under the prompt.
    acc = over(acc, hex(16.0, 24.0, 32.0), 0.7 * smoothstep(-0.16, -0.42, p.y));

    // The corners darken.
    let vignette = clamp(0.5 * pow(length(p / vec2<f32>(aspect * 0.62, 0.62)), 2.5), 0.0, 0.8);
    acc = vec4<f32>(acc.rgb * (1.0 - vignette), vignette + acc.a * (1.0 - vignette));

    // Snow, sparse, in two depths, swaying as it falls: a flake is a pixel,
    // or a cross of them up close, laid on after the steps so it stays whole.
    var snow = 0.0;
    for(var layer = 0; layer < 2; layer++) {
        let fl = f32(layer);
        let sway = vec2<f32>(sin(t * 0.3 + fl) * 0.01, 0.0);
        snow = max(
                snow,
                motes(
                    p + sway,
                    t,
                    0.06 + fl * 0.04,
                    vec2<f32>(-0.01 - fl * 0.006, -0.02 - fl * 0.015),
                    0.12,
                    0.0026 + fl * 0.0016,
                    fl * 5.0,
                ) * (0.55 + fl * 0.2),
            );
    }

    // Stepped and dithered, in the colours as they show on screen.
    let threshold = bayer(cell);
    let alpha = step_to(acc.a, ALPHA_STEPS, threshold);
    let shown = pow(max(acc.rgb, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
    let stepped = vec3<f32>(
            step_to(shown.r, COLOUR_STEPS, threshold),
            step_to(shown.g, COLOUR_STEPS, threshold),
            step_to(shown.b, COLOUR_STEPS, threshold),
        );
    var result = vec4<f32>(lin(stepped), alpha);
    if snow > 0.35 {
        let flake = lin(vec3<f32>(0.78, 0.86, 0.9)) * step_to(snow, 3.0, 0.5);
        result = vec4<f32>(result.rgb + flake, result.a);
    }
    return result;
}
