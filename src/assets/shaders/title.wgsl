// The scene behind the main menu: the hero, a tall backlit figure standing on
// a ledge at the left, looking far off at one of three skies. Everything is
// drawn here, smooth at any window size: the sky and what lies under it, the
// hero (a union of rounded limbs, breathing, his head drifting as he looks),
// the crimson threads the wind pulls off his back, and the light they stand in.
//
// The picture is laid out in units of the window's height, the origin at its
// middle and y upwards, so the hero is always 60 % of the screen tall.

struct UiVertexOutput {
    @location(0) uv: vec2<f32>,
    @location(1) border_widths: vec4<f32>,
    @location(2) border_radius_x: vec4<f32>,
    @location(3) border_radius_y: vec4<f32>,
    @location(4) @interpolate(flat) size: vec2<f32>,
    @builtin(position) position: vec4<f32>,
};

struct Globals {
    time: f32,
    delta_time: f32,
    frame_count: u32,
}

@group(0) @binding(1)
var<uniform> globals: Globals;

struct Title {
    // x: which scene (0 the tide at dusk, 1 the aurora over the dead city,
    // 2 the ember moon over the mountains).
    scene: vec4<f32>,
}

@group(1) @binding(0)
var<uniform> title: Title;

const TAU: f32 = 6.2831853;
// The hero's height, in window heights, and where his feet stand.
const HERO_HEIGHT: f32 = 0.6;
const FEET_Y: f32 = -0.31;
const HORIZON: f32 = -0.12;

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
    for (var i = 0; i < 5; i++) {
        sum += amplitude * noise(p);
        p = mat2x2<f32>(1.6, 1.2, -1.2, 1.6) * p + vec2<f32>(3.1, 1.7);
        amplitude *= 0.5;
    }
    return sum;
}

// Sharp-crested ridges, for mountains.
fn ridged(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var sum = 0.0;
    var amplitude = 0.55;
    for (var i = 0; i < 5; i++) {
        let n = 1.0 - abs(noise(p) * 2.0 - 1.0);
        sum += amplitude * n * n;
        p = p * 2.03 + vec2<f32>(5.3, 1.1);
        amplitude *= 0.48;
    }
    return sum;
}

fn aces(x: vec3<f32>) -> vec3<f32> {
    return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), vec3<f32>(0.0), vec3<f32>(1.0));
}

// ---------------------------------------------------------------- shapes

fn capsule(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, ra: f32, rb: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - ba * h) - mix(ra, rb, h);
}

fn ellipse(p: vec2<f32>, r: vec2<f32>) -> f32 {
    return (length(p / r) - 1.0) * min(r.x, r.y);
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

fn segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - ba * h);
}

// ---------------------------------------------------------------- the hero
// In hero space: feet at 0, the top of his head at about 1, facing right.

fn breath(t: f32) -> f32 {
    return sin(t * TAU / 5.2);
}

fn head_center(t: f32) -> vec2<f32> {
    // He looks off, his gaze drifting slowly along the horizon.
    let look = vec2<f32>(0.004 * sin(t * 0.21) + 0.002 * sin(t * 0.53), 0.003 * sin(t * 0.17 + 1.0));
    return vec2<f32>(0.016, 0.912 + 0.003 * breath(t - 0.4)) + look;
}

fn hero(q: vec2<f32>, t: f32) -> f32 {
    let b = breath(t);
    let lift = 0.0035 * b;
    // The arms hang loose and sway a hair with the breath and the wind.
    let sway = 0.004 * sin(t * 0.37) + 0.0015 * b;

    // Head and neck.
    let hc = head_center(t);
    var d = ellipse(q - hc, vec2<f32>(0.056, 0.064));
    d = smin(d, capsule(q, vec2<f32>(-0.004, 0.83 + lift), vec2<f32>(0.006, 0.875), 0.025, 0.023), 0.02);

    // Torso: chest, waist, pelvis, and the line of the shoulders.
    var body = capsule(q, vec2<f32>(0.004, 0.735 + lift), vec2<f32>(0.0, 0.625), 0.074 + 0.002 * b, 0.05);
    body = smin(body, capsule(q, vec2<f32>(0.0, 0.625), vec2<f32>(0.0, 0.525), 0.05, 0.064), 0.03);
    body = smin(body, capsule(q, vec2<f32>(-0.056, 0.79 + lift), vec2<f32>(0.058, 0.792 + lift), 0.036, 0.036), 0.04);
    d = smin(d, body, 0.025);

    // The far arm, half behind the body.
    let s1 = vec2<f32>(-0.056, 0.785 + lift);
    let e1 = vec2<f32>(-0.09 - sway * 0.5, 0.65 + lift * 0.5);
    let w1 = vec2<f32>(-0.086 - sway, 0.535);
    var arm = capsule(q, s1, e1, 0.031, 0.024);
    arm = smin(arm, capsule(q, e1, w1, 0.024, 0.018), 0.012);
    arm = smin(arm, ellipse(q - (w1 + vec2<f32>(-0.002, -0.034)), vec2<f32>(0.021, 0.033)), 0.012);
    d = smin(d, arm, 0.02);

    // The near arm.
    let s2 = vec2<f32>(0.054, 0.785 + lift);
    let e2 = vec2<f32>(0.088 + sway * 0.5, 0.652 + lift * 0.5);
    let w2 = vec2<f32>(0.086 + sway, 0.538);
    arm = capsule(q, s2, e2, 0.032, 0.025);
    arm = smin(arm, capsule(q, e2, w2, 0.025, 0.019), 0.012);
    arm = smin(arm, ellipse(q - (w2 + vec2<f32>(0.004, -0.035)), vec2<f32>(0.022, 0.034)), 0.012);
    d = smin(d, arm, 0.02);

    // The legs: his weight on the back one, the front a little ahead.
    let h1 = vec2<f32>(-0.028, 0.51);
    let k1 = vec2<f32>(-0.044, 0.28);
    let a1 = vec2<f32>(-0.05, 0.048);
    var leg = capsule(q, h1, k1, 0.053, 0.035);
    leg = smin(leg, capsule(q, k1, a1, 0.035, 0.021), 0.015);
    leg = smin(leg, capsule(q, k1 + vec2<f32>(-0.006, -0.05), k1 + vec2<f32>(-0.002, -0.13), 0.034, 0.024), 0.03);
    leg = smin(leg, capsule(q, a1, vec2<f32>(-0.004, 0.012), 0.022, 0.014), 0.02);
    leg = smin(leg, ellipse(q - (a1 + vec2<f32>(-0.01, -0.027)), vec2<f32>(0.022, 0.016)), 0.015);
    d = smin(d, leg, 0.022);

    let h2 = vec2<f32>(0.03, 0.51);
    let k2 = vec2<f32>(0.064, 0.283);
    let a2 = vec2<f32>(0.058, 0.048);
    leg = capsule(q, h2, k2, 0.053, 0.035);
    leg = smin(leg, capsule(q, k2, a2, 0.035, 0.021), 0.015);
    leg = smin(leg, capsule(q, k2 + vec2<f32>(-0.006, -0.05), k2 + vec2<f32>(-0.004, -0.13), 0.034, 0.024), 0.03);
    leg = smin(leg, capsule(q, a2, vec2<f32>(0.114, 0.012), 0.022, 0.014), 0.02);
    leg = smin(leg, ellipse(q - (a2 + vec2<f32>(-0.004, -0.027)), vec2<f32>(0.024, 0.016)), 0.015);
    d = smin(d, leg, 0.022);
    return d;
}

// The plate of the mask, on the side of the head he faces with.
fn mask_plate(q: vec2<f32>, t: f32) -> f32 {
    let hc = head_center(t);
    let head = ellipse(q - hc, vec2<f32>(0.056, 0.064));
    return max(ellipse(q - hc - vec2<f32>(0.032, -0.004), vec2<f32>(0.034, 0.052)), head + 0.003);
}

fn mask_crack(q: vec2<f32>, t: f32) -> f32 {
    let c = q - head_center(t);
    var d = segment(c, vec2<f32>(0.036, 0.046), vec2<f32>(0.03, 0.016));
    d = min(d, segment(c, vec2<f32>(0.03, 0.016), vec2<f32>(0.043, -0.006)));
    d = min(d, segment(c, vec2<f32>(0.043, -0.006), vec2<f32>(0.034, -0.042)));
    d = min(d, segment(c, vec2<f32>(0.03, 0.016), vec2<f32>(0.018, 0.024)));
    return d;
}

// The threads the wind draws off his back: strands of crimson light that
// stream behind him, ripple, and fray into pieces towards their ends.
fn threads(q: vec2<f32>, t: f32, px: f32) -> vec3<f32> {
    var light = vec3<f32>(0.0);
    for (var i = 0; i < 6; i++) {
        let fi = f32(i);
        let r = hash22(vec2<f32>(fi, 7.3));
        let origin = vec2<f32>(-0.05 - 0.02 * r.x, 0.68 + 0.27 * r.y);
        let reach = 0.45 + 0.4 * hash12(vec2<f32>(fi, 2.1));
        let s = (origin.x - q.x) / reach;
        if (s < 0.0 || s > 1.0) {
            continue;
        }
        let phase = fi * 1.7;
        let speed = 1.1 + 0.5 * r.x;
        let amplitude = 0.03 + 0.04 * hash12(vec2<f32>(fi, 5.7));
        let rise = -0.08 + 0.26 * hash12(vec2<f32>(fi, 8.9));
        let wave = sin(s * 6.0 - t * speed + phase) * amplitude + sin(s * 13.0 - t * speed * 1.7 + phase * 2.0) * amplitude * 0.3;
        let y = origin.y + s * rise + wave * s;
        // The slope, so a steep stretch is no thinner than a level one.
        let slope = (cos(s * 6.0 - t * speed + phase) * amplitude * 6.0 * s + rise) / reach;
        let dist = abs(q.y - y) / sqrt(1.0 + slope * slope);
        let width = mix(0.0035, 0.0008, s) + px * 0.6;
        // Fraying: whole pieces drop out further along the strand.
        let fray = smoothstep(0.25 + 0.5 * s, 0.6 + 0.4 * s, noise(vec2<f32>(s * 18.0 - t * 2.2, fi * 3.0)) + 0.35);
        let fade = pow(1.0 - s, 1.4) * smoothstep(0.0, 0.04, s) * fray;
        let core = smoothstep(width, width * 0.3, dist);
        let halo = exp(-dist / 0.012) * 0.22;
        let flicker = 0.85 + 0.15 * sin(t * 3.0 + fi * 2.3 + s * 9.0);
        light += vec3<f32>(1.0, 0.13, 0.2) * (core * 1.2 + halo) * fade * flicker;
    }
    return light;
}

// Draws the hero (with his threads) over `background`. `light_dir` points
// from him to the scene's main light, which edges his outline; `ambient` is
// what little fills his dark side.
fn draw_hero(p: vec2<f32>, background: vec3<f32>, hero_x: f32, t: f32, px: f32,
             light_dir: vec2<f32>, light: vec3<f32>, ambient: vec3<f32>) -> vec3<f32> {
    let q = (p - vec2<f32>(hero_x, FEET_Y)) / HERO_HEIGHT;
    let hpx = px / HERO_HEIGHT;
    var col = background;
    if (q.x > -1.0 && q.x < 0.0 && q.y > 0.5 && q.y < 1.2) {
        col += threads(q, t, hpx);
    }
    if (q.x < -0.16 || q.x > 0.2 || q.y < -0.03 || q.y > 1.02) {
        return col;
    }
    let d = hero(q, t);
    if (d > 0.03) {
        return col;
    }
    let e = 0.0015;
    let n = normalize(vec2<f32>(
        hero(q + vec2<f32>(e, 0.0), t) - hero(q - vec2<f32>(e, 0.0), t),
        hero(q + vec2<f32>(0.0, e), t) - hero(q - vec2<f32>(0.0, e), t),
    ) + vec2<f32>(1e-6));
    let facing = max(dot(n, light_dir), 0.0);
    // A thin hot rim where the light grazes the outline, a broader soft
    // bleed of it into the body, and the dark of the figure itself.
    let rim = exp(min(d, 0.0) / 0.0025) * pow(facing, 2.0);
    let bleed = exp(min(d, 0.0) / 0.009) * pow(facing, 3.0) * 0.12;
    let fill = max(dot(n, -light_dir), 0.0) * exp(min(d, 0.0) / 0.006) * 0.08;
    var body = vec3<f32>(0.025, 0.022, 0.035) + ambient * (0.04 + fill) + light * (rim * 1.3 + bleed);

    // The mask: a pale plate catching the light, its crack glowing.
    let plate = mask_plate(q, t);
    let plate_cover = smoothstep(hpx, -hpx, plate);
    let plate_lit = 0.12 + 0.6 * exp(min(plate, 0.0) / 0.004) * (0.2 + facing);
    body = mix(body, vec3<f32>(0.5, 0.55, 0.68) * (ambient * 0.5 + light * 0.3) * plate_lit + light * rim * 1.2, plate_cover);
    let crack = mask_crack(q, t);
    let pulse = 0.75 + 0.25 * sin(t * 1.3);
    body += vec3<f32>(1.0, 0.12, 0.18) * (smoothstep(0.003 + hpx, 0.001, crack) * 2.2 * pulse) * plate_cover;

    let cover = smoothstep(hpx * 0.75, -hpx * 0.75, d);
    col = mix(col, body, cover);
    // The crack's glow spills past the plate.
    col += vec3<f32>(1.0, 0.12, 0.18) * exp(-crack / 0.012) * 0.12 * pulse;
    return col;
}

// Small round motes drifting in front of the scene, on a grid of cells each
// holding at most one; `drift` is how they travel, per second.
fn motes(p: vec2<f32>, t: f32, cell: f32, drift: vec2<f32>, chance: f32, size: f32, seed: f32) -> f32 {
    let moved = p - drift * t;
    let id = floor(moved / cell);
    var sum = 0.0;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let c = id + vec2<f32>(f32(i), f32(j));
            let h = hash12(c + seed);
            if (h > chance) {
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

// ---------------------------------------------------------------- scene 0
// The tide at dusk: a low sun over the sea, clouds lit from beneath, the
// glitter of its path on the water, birds far off, and the hero on a cliff.

fn tide(p: vec2<f32>, t: f32, px: f32, hero_x: f32, aspect: f32) -> vec3<f32> {
    let sun = vec2<f32>(0.1, HORIZON + 0.06);
    let sun_color = vec3<f32>(1.0, 0.62, 0.32);
    let to_sun = p - sun;
    let sun_d = length(to_sun * vec2<f32>(0.8, 1.0));
    var col: vec3<f32>;

    if (p.y > HORIZON) {
        let hy = p.y - HORIZON;
        col = mix(vec3<f32>(1.15, 0.5, 0.26), vec3<f32>(0.62, 0.3, 0.42), smoothstep(0.0, 0.22, hy));
        col = mix(col, vec3<f32>(0.08, 0.08, 0.2), smoothstep(0.12, 0.62, hy));
        col += sun_color * (exp(-sun_d * 2.2) * 0.35 + exp(-sun_d * 9.0) * 0.7);
        col += vec3<f32>(3.0, 2.2, 1.4) * smoothstep(0.034 + px, 0.034 - px, length(to_sun));

        // High wisps, barely moving.
        let wisp = fbm(vec2<f32>(p.x * 1.4 + t * 0.004, p.y * 9.0));
        col += vec3<f32>(1.0, 0.6, 0.55) * smoothstep(0.55, 0.8, wisp) * smoothstep(0.15, 0.4, hy) * 0.1;

        // Two decks of cloud, the lower one sliding faster, lit on the side
        // that faces the sun.
        for (var layer = 0; layer < 2; layer++) {
            let fl = f32(layer);
            let scale = vec2<f32>(2.2 + fl * 1.3, 7.0 + fl * 3.0);
            let c = vec2<f32>(p.x + t * (0.005 + fl * 0.004) + fl * 7.0, p.y) * scale;
            let n = fbm(c);
            let towards_sun = normalize(-to_sun + vec2<f32>(0.0, 0.0001)) * vec2<f32>(0.05, 0.02);
            let n_lit = fbm(c + towards_sun * scale);
            let band = smoothstep(0.02 + fl * 0.02, 0.1 + fl * 0.04, hy) * smoothstep(0.55 - fl * 0.25, 0.25 - fl * 0.12, hy);
            let density = smoothstep(0.48, 0.75, n) * band;
            let lit = clamp((n - n_lit) * 6.0 + 0.35, 0.0, 1.0);
            let near_sun = exp(-sun_d * 2.0);
            let shade = mix(vec3<f32>(0.2, 0.11, 0.2), vec3<f32>(0.42, 0.2, 0.3), smoothstep(0.3, 0.0, hy));
            let cloud = shade + sun_color * (lit * (0.35 + 1.4 * near_sun));
            col = mix(col, cloud, density * 0.92);
        }

        // Far headlands at the right, blue in the haze.
        let land = HORIZON + 0.018 * smoothstep(0.55, 0.75, p.x) * (0.6 + 0.6 * fbm(vec2<f32>(p.x * 6.0, 1.0)))
            + 0.008 * smoothstep(-0.2, -0.05, p.x) * smoothstep(0.1, -0.05, p.x);
        col = mix(col, vec3<f32>(0.38, 0.2, 0.3), smoothstep(land + px, land - px, p.y) * 0.85);

        // Birds, gliding home across the sun's side of the sky.
        for (var i = 0; i < 3; i++) {
            let fi = f32(i);
            let span = aspect + 0.4;
            let bx = fract(t * (0.006 + fi * 0.0015) + fi * 0.37) * span - span * 0.5;
            let by = 0.06 + fi * 0.035 + 0.008 * sin(t * 0.4 + fi * 2.0);
            let flap = sin(t * (5.0 + fi) + fi * 9.0);
            let size = 0.007 - fi * 0.0012;
            let rel = (p - vec2<f32>(bx, by)) / size;
            let wing = vec2<f32>(abs(rel.x), rel.y);
            let tip = vec2<f32>(1.0, 0.25 + 0.55 * flap);
            let bird = segment(wing, vec2<f32>(0.0, 0.0), vec2<f32>(0.45, 0.25 + 0.1 * flap)) ;
            let bird2 = segment(wing, vec2<f32>(0.45, 0.25 + 0.1 * flap), tip);
            let dist = min(bird, bird2) * size;
            col = mix(col, vec3<f32>(0.1, 0.05, 0.1), smoothstep(px * 1.2, 0.0, dist - size * 0.05) * 0.8);
        }
    } else {
        // The sea: the sky's horizon mirrored dark, its swell read in
        // perspective, and the sun's path glittering on it.
        let depth = HORIZON - p.y;
        let z = 0.03 / (depth + 0.004);
        let w = vec2<f32>(p.x * z * 2.0, z);
        let swell = fbm(vec2<f32>(w.x * 1.5, w.y * 6.0) + vec2<f32>(t * 0.03, -t * 0.22));
        col = mix(vec3<f32>(0.62, 0.28, 0.24), vec3<f32>(0.05, 0.05, 0.11), smoothstep(0.0, 0.2, depth));
        col *= 0.75 + 0.5 * swell;
        let width = 0.03 + depth * 0.3;
        let across = (p.x - sun.x) / width;
        let path = exp(-across * across);
        // Glints on the water: short horizontal flecks, laid on the sea's
        // own plane so they grow as they near.
        let plane = vec2<f32>((p.x - sun.x) * z * 18.0, z * 70.0);
        let g1 = noise(plane * vec2<f32>(1.0, 3.0) + vec2<f32>(t * 0.6, -t * 1.6));
        let g2 = noise(plane * vec2<f32>(1.7, 4.0) + vec2<f32>(-t * 0.4, t * 1.1) + 9.0);
        let glitter = smoothstep(0.55, 0.85, g1 * g2 * 1.6);
        col += sun_color * path * (0.18 + glitter * 1.4) * (1.0 - smoothstep(0.0, 0.4, depth) * 0.6);
        col += sun_color * exp(-depth * 60.0) * 0.3 * exp(-abs(p.x - sun.x) * 1.5);
    }

    // The cliff the hero stands on, falling away to the sea past him.
    let edge = hero_x + 0.16;
    let roughness = (fbm(vec2<f32>(p.x * 9.0, 3.0)) - 0.5) * 0.02;
    var top = FEET_Y + 0.003 + roughness * smoothstep(hero_x + 0.03, hero_x + 0.12, p.x)
        + smoothstep(hero_x - 0.05, -aspect * 0.5, p.x) * 0.05;
    top -= smoothstep(edge - 0.04, edge + 0.2, p.x) * 0.5 + max(p.x - edge, 0.0) * 1.5;
    let rock = smoothstep(top + px, top - px, p.y);
    if (rock > 0.0) {
        let grain = fbm(p * vec2<f32>(14.0, 30.0));
        var stone = vec3<f32>(0.035, 0.025, 0.04) * (0.6 + 0.8 * grain);
        // The sun catches the cliff's lip.
        stone += sun_color * exp(-max(top - p.y, 0.0) / 0.006) * 0.35 * smoothstep(hero_x - 0.3, edge, p.x);
        col = mix(col, stone, rock);
    }
    // Grass along the lip, stirring in the wind.
    let blade_x = p.x * 260.0;
    let blade = floor(blade_x);
    let bh = hash12(vec2<f32>(blade, 4.0));
    let bend = sin(t * 1.6 + blade * 0.15) * 0.3 + 0.2;
    let height = (0.006 + 0.014 * bh) * step(p.x, edge) * smoothstep(-aspect * 0.5, hero_x - 0.2, p.x);
    let along = (p.y - top) / max(height, 0.0001);
    let offset = fract(blade_x) - 0.5 - bend * along * along;
    let grass = step(0.0, along) * step(along, 1.0) * smoothstep(0.5 * (1.0 - along) + 0.1, 0.0, abs(offset));
    col = mix(col, vec3<f32>(0.03, 0.02, 0.03) + sun_color * along * 0.12, grass * step(0.0001, height));

    let light_dir = normalize(vec2<f32>(1.0, 0.05));
    col = draw_hero(p, col, hero_x, t, px, light_dir, sun_color * 1.6, vec3<f32>(0.35, 0.25, 0.45));

    // Warm motes of spray and pollen, drifting off the sea.
    col += sun_color * motes(p, t, 0.1, vec2<f32>(-0.012, 0.004), 0.12, 0.0022, 1.0) * 0.4;
    return col;
}

// ---------------------------------------------------------------- scene 1
// The aurora over the dead city: curtains of green light rippling over a
// starry sky, ruined towers fading back into the fog, snow drifting down,
// and the hero on a rooftop's edge.

fn aurora(p: vec2<f32>, t: f32, px: f32, hero_x: f32, aspect: f32) -> vec3<f32> {
    let hy = p.y - HORIZON;
    var col = mix(vec3<f32>(0.03, 0.1, 0.13), vec3<f32>(0.01, 0.015, 0.045), smoothstep(0.0, 0.5, hy));

    // Stars, twinkling.
    let cell = 0.012;
    let id = floor(p / cell);
    let h = hash12(id);
    if (h > 0.93) {
        let at = (id + hash22(id)) * cell;
        let dist = length(p - at);
        let twinkle = 0.55 + 0.45 * sin(t * (1.5 + 3.0 * h) + h * 80.0);
        col += vec3<f32>(0.8, 0.9, 1.0) * exp(-dist * dist / (px * px * 1.5)) * twinkle * (h - 0.93) * 18.0 * smoothstep(0.0, 0.25, hy);
    }

    // Two curtains, rippling and folding, green at their hems and violet up
    // where they thin out.
    for (var layer = 0; layer < 2; layer++) {
        let fl = f32(layer);
        let x = p.x * (1.0 + fl * 0.4) + fl * 3.0;
        let fold = fbm(vec2<f32>(x * 1.2 + t * 0.025, t * 0.04 + fl));
        let hem = 0.08 + fl * 0.1 + 0.16 * fold + 0.03 * sin(x * 3.0 + t * 0.3);
        let above = p.y - hem;
        let rays = 0.55 + 0.45 * noise(vec2<f32>(x * 60.0 + fold * 30.0, t * 0.4));
        let shape = smoothstep(-0.012, 0.008, above) * exp(-max(above, 0.0) / (0.12 + 0.05 * fl));
        let breath = 0.75 + 0.25 * sin(t * 0.35 + fl * 2.0 + x * 1.5);
        let tint = mix(vec3<f32>(0.15, 1.0, 0.55), vec3<f32>(0.55, 0.2, 0.9), smoothstep(0.0, 0.22, above));
        col += tint * shape * rays * breath * (0.55 - fl * 0.2) * smoothstep(-0.02, 0.15, hy);
    }

    // A falling star, now and then.
    let every = 9.0;
    let k = floor(t / every);
    let since = t - k * every;
    if (since < 0.9) {
        let r = hash22(vec2<f32>(k, 3.0));
        let start = vec2<f32>(-0.2 + r.x * 0.9, 0.42 - r.y * 0.08);
        let head = start + vec2<f32>(-0.5, -0.18) * since;
        let dir = normalize(vec2<f32>(-0.5, -0.18));
        let rel = p - head;
        let along = dot(rel, -dir);
        let off = abs(dot(rel, vec2<f32>(-dir.y, dir.x)));
        let fade = sin(since / 0.9 * 3.14159);
        col += vec3<f32>(0.8, 0.95, 1.0) * smoothstep(px * 1.5, 0.0, off) * smoothstep(0.12, 0.0, along) * step(0.0, along) * fade;
    }

    // The ruined towers: a far row lost in the fog and a nearer, darker
    // one, a few of its windows still lit.
    for (var layer = 0; layer < 3; layer++) {
        let fl = f32(layer);
        let width = 0.05 - fl * 0.01;
        let x = p.x + fl * 1.37 + t * 0.002 * (fl + 1.0);
        let column = floor(x / width);
        let r = hash22(vec2<f32>(column, fl * 11.0));
        var top = HORIZON + 0.02 + r.x * (0.08 + fl * 0.05) + fl * 0.01;
        // Broken crowns, slanting down to one side.
        let within = fract(x / width);
        top -= step(0.6, r.y) * within * 0.03;
        let gap = step(0.08, within) * step(within, 0.92);
        let tower = smoothstep(top + px, top - px, p.y) * mix(1.0, gap, step(0.5, r.y));
        let fog = vec3<f32>(0.05, 0.14, 0.16);
        let tower_col = mix(fog, vec3<f32>(0.01, 0.02, 0.03), (fl + 1.0) / 3.0);
        col = mix(col, tower_col, tower);
        if (layer == 2) {
            let win = floor(vec2<f32>(x, p.y) / vec2<f32>(width / 5.0, 0.012));
            let lit = step(0.965, hash12(win + 9.0)) * tower * step(p.y, top - 0.01)
                * smoothstep(HORIZON - 0.35, HORIZON - 0.05, p.y);
            let flick = 0.6 + 0.4 * sin(t * (0.5 + hash12(win)) + hash12(win) * 50.0);
            let cellp = fract(vec2<f32>(x, p.y) / vec2<f32>(width / 5.0, 0.012));
            let pane = step(0.25, cellp.x) * step(cellp.x, 0.75) * step(0.3, cellp.y) * step(cellp.y, 0.8);
            col += vec3<f32>(1.0, 0.7, 0.35) * lit * pane * flick * 0.6;
        }
        // Fog drifting between the rows.
        let mist = fbm(vec2<f32>(p.x * 3.0 - t * (0.01 + fl * 0.006), p.y * 12.0 + fl * 4.0));
        let low = exp(-max(p.y - HORIZON + 0.02, 0.0) / 0.05);
        col = mix(col, fog * 1.4, smoothstep(0.35, 0.8, mist) * low * 0.35);
    }

    // The streets below are lost in a glowing fog.
    let street_fog = fbm(vec2<f32>(p.x * 2.0 - t * 0.008, p.y * 5.0));
    col = mix(col, vec3<f32>(0.04, 0.12, 0.14) * (0.7 + 0.6 * street_fog), smoothstep(HORIZON - 0.12, HORIZON - 0.45, p.y) * 0.8);

    // The rooftop he stands on, its lip running out past him.
    let edge = hero_x + 0.22;
    let top = FEET_Y + 0.002;
    let roof = smoothstep(top + px, top - px, p.y) * smoothstep(edge + px, edge - px, p.x);
    if (roof > 0.0) {
        var slab = vec3<f32>(0.012, 0.018, 0.026) * (0.7 + 0.6 * fbm(p * 30.0));
        slab += vec3<f32>(0.2, 0.7, 0.5) * exp(-max(top - p.y, 0.0) / 0.004) * 0.25;
        slab = mix(slab, vec3<f32>(0.03, 0.06, 0.07), smoothstep(0.012, 0.0, abs(p.y - (top - 0.014))) * 0.6);
        col = mix(col, slab, roof);
    }
    // A bent antenna at the roof's far end, its light blinking.
    let mast = segment(p, vec2<f32>(hero_x - 0.24, top), vec2<f32>(hero_x - 0.22, top + 0.28));
    col = mix(col, vec3<f32>(0.01, 0.015, 0.02), smoothstep(0.003 + px, 0.003, mast));
    let tip = length(p - vec2<f32>(hero_x - 0.22, top + 0.285));
    let blink = pow(0.5 + 0.5 * sin(t * 1.6), 6.0);
    col += vec3<f32>(1.0, 0.15, 0.12) * (exp(-tip / 0.004) * 1.4 + exp(-tip / 0.03) * 0.25) * blink;

    let light_dir = normalize(vec2<f32>(0.7, 0.75));
    col = draw_hero(p, col, hero_x, t, px, light_dir, vec3<f32>(0.25, 0.95, 0.65) * 1.1, vec3<f32>(0.2, 0.35, 0.45));

    // Snow, in three depths, swaying as it falls.
    for (var layer = 0; layer < 3; layer++) {
        let fl = f32(layer);
        let sway = vec2<f32>(sin(t * 0.3 + fl) * 0.01, 0.0);
        col += vec3<f32>(0.75, 0.85, 0.9) * motes(p + sway, t, 0.045 + fl * 0.03, vec2<f32>(-0.01 - fl * 0.006, -0.02 - fl * 0.015), 0.35, 0.0012 + fl * 0.0011, fl * 5.0) * (0.25 + fl * 0.12);
    }
    return col;
}

// ---------------------------------------------------------------- scene 2
// The ember moon: a vast moon low over ranges of mountains, mist pooling in
// the valleys, thin cloud sliding across its face, embers rising, and the
// hero on an outcrop.

fn ember_moon(p: vec2<f32>, t: f32, px: f32, hero_x: f32, aspect: f32) -> vec3<f32> {
    let moon = vec2<f32>(0.36, 0.12);
    let radius = 0.17;
    let hy = p.y - HORIZON;
    var col = mix(vec3<f32>(0.5, 0.13, 0.12), vec3<f32>(0.05, 0.02, 0.06), smoothstep(-0.05, 0.6, hy));
    let md = length(p - moon);
    col += vec3<f32>(1.0, 0.45, 0.35) * (exp(-max(md - radius, 0.0) * 6.0) * 0.35 + exp(-max(md - radius, 0.0) * 25.0) * 0.4);

    // The moon: its seas mottled, its limb darkened.
    if (md < radius + px) {
        let local = (p - moon) / radius;
        let limb = sqrt(max(1.0 - dot(local, local), 0.0));
        let seas = fbm(local * 2.5 + 4.0);
        let craters = fbm(local * 9.0);
        var face = vec3<f32>(1.25, 0.95, 0.85) * (0.55 + 0.45 * limb);
        face *= 1.0 - smoothstep(0.45, 0.7, seas) * 0.35 - craters * 0.12;
        col = mix(col, face, smoothstep(radius + px, radius - px, md));
    }

    // Thin cloud sliding across, lit where it crosses the moon.
    let c = vec2<f32>(p.x * 2.0 + t * 0.01, p.y * 10.0);
    let n = fbm(c);
    let density = smoothstep(0.5, 0.78, n) * smoothstep(0.0, 0.08, hy);
    let glow = exp(-max(md - radius * 0.6, 0.0) * 8.0);
    col = mix(col, vec3<f32>(0.16, 0.05, 0.08) + vec3<f32>(1.0, 0.55, 0.45) * glow * 0.6, density * 0.8);

    // Ranges of mountains, each nearer one darker and less hazed, mist
    // flowing in the valleys between them.
    for (var layer = 0; layer < 4; layer++) {
        let fl = f32(layer);
        let freq = 1.6 + fl * 0.9;
        let ridge = HORIZON + 0.1 - fl * 0.06 + (0.11 - fl * 0.012) * ridged(vec2<f32>(p.x * freq + fl * 17.0 + t * 0.0015 * fl, fl * 3.0));
        let hill = smoothstep(ridge + px, ridge - px, p.y);
        let haze = vec3<f32>(0.5, 0.16, 0.16);
        let far = 1.0 - fl / 3.5;
        var rock = mix(vec3<f32>(0.02, 0.01, 0.02), haze, far * 0.75);
        // The moon rims the crests turned toward it.
        rock += vec3<f32>(1.0, 0.5, 0.4) * exp(-max(ridge - p.y, 0.0) / 0.004) * 0.25 * far * smoothstep(-0.6, 0.4, p.x);
        col = mix(col, rock, hill);
        let mist = fbm(vec2<f32>(p.x * 2.5 - t * (0.012 + fl * 0.005), p.y * 8.0 + fl * 5.0));
        let valley = exp(-abs(p.y - (ridge - 0.05)) / 0.035);
        col = mix(col, haze * 1.2, smoothstep(0.4, 0.75, mist) * valley * 0.45 * far);
    }

    // The outcrop he stands on, its lip catching the moon.
    let edge = hero_x + 0.14;
    var top = FEET_Y + 0.002 + (fbm(vec2<f32>(p.x * 7.0, 9.0)) - 0.5) * 0.015 * smoothstep(hero_x + 0.06, edge, p.x);
    top -= smoothstep(edge - 0.03, edge + 0.12, p.x) * 0.35;
    top += smoothstep(hero_x - 0.1, -aspect * 0.5, p.x) * 0.03;
    let rock = smoothstep(top + px, top - px, p.y);
    if (rock > 0.0) {
        var stone = vec3<f32>(0.03, 0.012, 0.018) * (0.6 + 0.8 * fbm(p * vec2<f32>(18.0, 26.0)));
        stone += vec3<f32>(1.0, 0.55, 0.45) * exp(-max(top - p.y, 0.0) / 0.005) * 0.3;
        col = mix(col, stone, rock);
    }

    let light_dir = normalize(vec2<f32>(0.85, 0.5));
    col = draw_hero(p, col, hero_x, t, px, light_dir, vec3<f32>(1.0, 0.7, 0.62) * 1.5, vec3<f32>(0.5, 0.18, 0.22));

    // Embers rising on the warm air, the nearest ones larger and softer.
    for (var layer = 0; layer < 3; layer++) {
        let fl = f32(layer);
        let sway = vec2<f32>(sin(p.y * 6.0 + t * 0.8 + fl) * 0.015, 0.0);
        let ember = motes(p + sway, t, 0.07 + fl * 0.04, vec2<f32>(0.008 + fl * 0.004, 0.025 + fl * 0.02), 0.22, 0.0014 + fl * 0.0016, 20.0 + fl * 7.0);
        col += vec3<f32>(1.0, 0.42, 0.12) * ember * (0.9 - fl * 0.2);
    }
    return col;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let size = in.size;
    let aspect = size.x / size.y;
    let p = vec2<f32>((in.uv.x - 0.5) * aspect, 0.5 - in.uv.y);
    let px = 1.0 / size.y;
    let t = globals.time;
    // The hero stands a fifth of the way across a 16:9 frame, which wider
    // windows only widen around.
    let frame = min(aspect, 16.0 / 9.0);
    let hero_x = -frame * 0.5 + frame * 0.21;

    var col: vec3<f32>;
    let scene = i32(title.scene.x + 0.5);
    if (scene == 1) {
        col = aurora(p, t, px, hero_x, aspect);
    } else if (scene == 2) {
        col = ember_moon(p, t, px, hero_x, aspect);
    } else {
        col = tide(p, t, px, hero_x, aspect);
    }

    // The corners darken, and a fine grain keeps the gradients from banding.
    let vignette = 1.0 - 0.45 * pow(length(p / vec2<f32>(aspect * 0.62, 0.62)), 2.5);
    col *= clamp(vignette, 0.0, 1.0);
    col = aces(col * 1.05);
    col += (hash12(in.position.xy + fract(t) * 97.0) - 0.5) / 255.0 * 1.5;
    // The colours above are picked as they show on screen; the target takes
    // linear light.
    return vec4<f32>(pow(max(col, vec3<f32>(0.0)), vec3<f32>(2.2)), 1.0);
}
