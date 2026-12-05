// The scene the main menu stands over, laid over the chapter's skyline as it
// pans by: the aurora rippling over it, stars, fog drifting through the
// streets, snow, and on the left the hero sitting on the edge of a rooftop,
// legs hanging over the drop, breathing, looking far off, bare-faced, his
// mask in his lap under his hand. Once a button wakes the screen he
// takes it up and puts it on: the eye catches, light bursts off his face,
// and his threads thrash as if something ran through him.
//
// The picture is laid out in units of the window's height, the origin at its
// middle and y upwards. It is drawn premultiplied: light (the aurora, the
// stars, the threads) only adds to the skyline under it, while the rooftop
// and the hero cover it.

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
    // x: when a button woke the screen, on the globals' clock; far ahead
    // while it waits. y: how long after that the mask meets his face.
    woke: vec4<f32>,
}

@group(1) @binding(0)
var<uniform> title: Title;

const TAU: f32 = 6.2831853;
// How tall the hero would stand, in window heights.
const HERO_SCALE: f32 = 0.72;
// The top of the roof he sits on.
const ROOF_Y: f32 = -0.06;
// Where the roof ends, past his seat, in his own units.
const EDGE: f32 = 0.17;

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

// The colours are picked as they show on screen; the target takes linear
// light.
fn lin(c: vec3<f32>) -> vec3<f32> {
    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(2.2));
}

fn hex(r: f32, g: f32, b: f32) -> vec3<f32> {
    return vec3<f32>(r, g, b) / 255.0;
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

fn rotate(v: vec2<f32>, a: f32) -> vec2<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec2<f32>(c * v.x - s * v.y, s * v.x + c * v.y);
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

// How far along a → b the point `p` stands, 0 to 1.
fn along(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let ba = b - a;
    return clamp(dot(p - a, ba) / dot(ba, ba), 0.0, 1.0);
}

// ---------------------------------------------------------------- the hero
// In his own units (the height he would stand), the origin where he sits on
// the roof's edge, facing right.

struct Rig {
    breath: f32,
    pelvis: vec2<f32>,
    chest: vec2<f32>,
    neck: vec2<f32>,
    head: vec2<f32>,
    near_shoulder: vec2<f32>,
    far_shoulder: vec2<f32>,
    near_elbow: vec2<f32>,
    near_wrist: vec2<f32>,
    far_elbow: vec2<f32>,
    far_wrist: vec2<f32>,
    near_hip: vec2<f32>,
    near_knee: vec2<f32>,
    near_ankle: vec2<f32>,
    far_hip: vec2<f32>,
    far_knee: vec2<f32>,
    far_ankle: vec2<f32>,
    // Where the mask is, and how it is turned: on his face once it is on.
    mask_at: vec2<f32>,
    mask_turn: f32,
    // 1 once the mask is on.
    masked: f32,
}

// Seconds since the mask met his face; negative before.
fn since_on(t: f32) -> f32 {
    return t - title.woke.x - title.woke.y;
}

// How hard the threads thrash, 0 to 1: a jolt as the mask goes on, dying
// away over a second and a half.
fn spasm(t: f32) -> f32 {
    let k = since_on(t);
    if (k < 0.0 || k > 1.6) {
        return 0.0;
    }
    return smoothstep(0.0, 0.04, k) * pow(1.0 - k / 1.6, 1.6);
}

fn pose(t: f32) -> Rig {
    var r: Rig;
    // A slow, deep breath: the chest swells and rises, the shoulders lift,
    // the head rides up with them.
    let b = sin(t * TAU / 4.4);
    let inhale = 0.5 + 0.5 * b;
    r.breath = b;
    let jolt = spasm(t);
    // His gaze drifts along the horizon; the jolt snaps his head about.
    let look = vec2<f32>(0.004 * sin(t * 0.19) + 0.002 * sin(t * 0.47), 0.003 * sin(t * 0.13 + 1.0))
        + vec2<f32>(-0.006, 0.004) * jolt * sin(t * 40.0);
    r.pelvis = vec2<f32>(-0.005, 0.068);
    r.chest = vec2<f32>(0.028 - 0.004 * inhale, 0.262 + 0.01 * inhale);
    r.neck = vec2<f32>(0.046, 0.332 + 0.012 * inhale);
    r.head = vec2<f32>(0.08, 0.412 + 0.012 * inhale) + look;
    r.near_shoulder = vec2<f32>(0.046, 0.318 + 0.013 * inhale);
    r.far_shoulder = vec2<f32>(-0.028, 0.324 + 0.013 * inhale);
    // Taking the mask up from his lap, turning it to him, and putting it on,
    // then the hand back down.
    let k = t - title.woke.x;
    let on_face = title.woke.y;
    let lift = smoothstep(0.0, 0.45, k);
    let bring = smoothstep(0.45, on_face, k);
    let back = smoothstep(on_face + 0.2, on_face + 0.75, k);
    let rest = vec2<f32>(0.135, 0.132 + 0.002 * inhale);
    let up = vec2<f32>(0.2, 0.25);
    // Leaning into it as it comes to his face.
    r.head += vec2<f32>(0.008, -0.006) * bring * (1.0 - back);
    let at_face = r.head + vec2<f32>(0.07, -0.045);
    var wrist = mix(mix(rest, up, lift), at_face, bring);
    wrist = mix(wrist, rest, back);
    r.near_wrist = wrist;
    r.near_elbow = elbow(r.near_shoulder, wrist, 0.136, 0.11);
    let lying = vec2<f32>(0.075, 0.122 + 0.002 * inhale);
    let held = mix(lying - rest, vec2<f32>(-0.07, 0.045), bring);
    r.masked = step(on_face, k);
    r.mask_at = mix(wrist + held, r.head, r.masked);
    r.mask_turn = mix(mix(1.1, 0.35, lift), 0.0, bring) * (1.0 - r.masked);
    r.far_elbow = vec2<f32>(-0.07, 0.19 + 0.005 * inhale);
    r.far_wrist = vec2<f32>(-0.096, 0.04);
    // The legs hang over the drop and swing, slowly, out of step.
    let swing_near = 0.07 * sin(t * 0.8);
    let swing_far = 0.07 * sin(t * 0.8 + 2.4);
    r.near_hip = vec2<f32>(0.018, 0.062);
    r.near_knee = vec2<f32>(0.205, 0.07);
    r.near_ankle = r.near_knee + rotate(vec2<f32>(0.012, -0.235), swing_near);
    r.far_hip = vec2<f32>(-0.004, 0.068);
    r.far_knee = vec2<f32>(0.188, 0.082);
    r.far_ankle = r.far_knee + rotate(vec2<f32>(0.0, -0.235), swing_far);
    return r;
}

// The elbow of an arm `upper` and `fore` long reaching from `shoulder` to
// `wrist`, bent down and out.
fn elbow(shoulder: vec2<f32>, wrist: vec2<f32>, upper: f32, fore: f32) -> vec2<f32> {
    let to = wrist - shoulder;
    let d = clamp(length(to), abs(upper - fore) + 0.001, upper + fore - 0.001);
    let dir = normalize(to);
    let a = (upper * upper - fore * fore + d * d) / (2.0 * d);
    let h = sqrt(max(upper * upper - a * a, 0.0));
    return shoulder + dir * a + vec2<f32>(dir.y, -dir.x) * h;
}

fn foot(q: vec2<f32>, ankle: vec2<f32>, knee: vec2<f32>) -> f32 {
    // Pointed down and out a little, as a hanging foot falls.
    let down = normalize(ankle - knee);
    let toe = ankle + rotate(down, 1.2) * 0.058;
    var d = capsule(q, ankle, toe, 0.021, 0.012);
    d = smin(d, ellipse(q - (ankle - down * 0.004 - vec2<f32>(0.012, 0.0)), vec2<f32>(0.017, 0.02)), 0.012);
    return d;
}

// The carved mask's profile, in front of the hood.
fn face_shape(c: vec2<f32>) -> f32 {
    var face = ellipse(c - vec2<f32>(0.024, -0.006), vec2<f32>(0.042, 0.058));
    face = smin(face, ellipse(c - vec2<f32>(0.06, -0.014), vec2<f32>(0.01, 0.014)), 0.01);
    face = smin(face, ellipse(c - vec2<f32>(0.046, -0.052), vec2<f32>(0.017, 0.012)), 0.01);
    return face;
}

// The head inside its hood of smoke, the mask in front.
fn head_shape(q: vec2<f32>, r: Rig, t: f32) -> f32 {
    let c = q - r.head;
    var hood = ellipse(c - vec2<f32>(-0.012, 0.006), vec2<f32>(0.066, 0.074));
    // The hood's back edge is smoke, never quite still.
    let ang = atan2(c.y, c.x);
    hood += (noise(vec2<f32>(ang * 3.0 + t * 0.6, t * 0.35)) - 0.5) * 0.014 * smoothstep(-0.02, -0.07, c.x);
    var d = min(hood, face_shape(c));
    d = smin(d, capsule(q, r.neck, r.head - vec2<f32>(0.012, 0.05), 0.027, 0.025), 0.02);
    return d;
}

fn torso(q: vec2<f32>, r: Rig) -> f32 {
    let lean = atan2(r.chest.x - r.pelvis.x, r.chest.y - r.pelvis.y);
    let chest = ellipse(rotate(q - r.chest, lean), vec2<f32>(0.084 + 0.004 * r.breath, 0.07));
    var d = capsule(q, r.chest - vec2<f32>(0.0, 0.04), r.pelvis + vec2<f32>(0.004, 0.04), 0.058, 0.046);
    d = smin(d, chest, 0.04);
    d = smin(d, ellipse(q - r.pelvis, vec2<f32>(0.064, 0.05)), 0.04);
    d = smin(d, capsule(q, r.neck - vec2<f32>(0.0, 0.01), (r.near_shoulder + r.far_shoulder) * 0.5, 0.03, 0.04), 0.03);
    return d;
}

// The parts, from the farthest to the nearest.
fn part(i: i32, q: vec2<f32>, r: Rig, t: f32) -> f32 {
    switch i {
        case 0: {
            // The far arm, propped behind him on the roof.
            var d = capsule(q, r.far_shoulder, r.far_elbow, 0.03, 0.024);
            d = smin(d, capsule(q, r.far_elbow, r.far_wrist, 0.025, 0.017), 0.014);
            d = smin(d, ellipse(q - (r.far_wrist + vec2<f32>(-0.008, -0.022)), vec2<f32>(0.03, 0.015)), 0.012);
            return d;
        }
        case 1: {
            var d = capsule(q, r.far_hip, r.far_knee, 0.05, 0.036);
            d = smin(d, capsule(q, r.far_knee, r.far_ankle, 0.034, 0.019), 0.014);
            d = smin(d, foot(q, r.far_ankle, r.far_knee), 0.012);
            return d;
        }
        case 2: {
            return torso(q, r);
        }
        case 3: {
            var d = capsule(q, r.near_hip, r.near_knee, 0.05, 0.036);
            d = smin(d, ellipse(q - r.near_knee, vec2<f32>(0.037, 0.035)), 0.01);
            d = smin(d, capsule(q, r.near_knee, r.near_ankle, 0.036, 0.019), 0.014);
            // The calf swells at the back of the shin.
            let shin = r.near_ankle - r.near_knee;
            let back = normalize(vec2<f32>(shin.y, -shin.x)) * -0.008;
            d = smin(d, capsule(q, r.near_knee + shin * 0.15 + back, r.near_knee + shin * 0.55 + back, 0.034, 0.024), 0.02);
            d = smin(d, foot(q, r.near_ankle, r.near_knee), 0.012);
            return d;
        }
        case 4: {
            return head_shape(q, r, t);
        }
        default: {
            // The near arm, its forearm resting on the knee.
            var d = ellipse(q - r.near_shoulder - vec2<f32>(0.004, -0.008), vec2<f32>(0.04, 0.038));
            d = smin(d, capsule(q, r.near_shoulder, r.near_elbow, 0.032, 0.025), 0.02);
            d = smin(d, capsule(q, r.near_elbow, r.near_elbow + (r.near_wrist - r.near_elbow) * 0.45, 0.029, 0.024), 0.012);
            d = smin(d, capsule(q, r.near_elbow, r.near_wrist, 0.026, 0.017), 0.012);
            d = smin(d, ellipse(q - (r.near_wrist + vec2<f32>(0.02, -0.01)), vec2<f32>(0.025, 0.021)), 0.012);
            return d;
        }
    }
}

// The light of the scene, in his units: the aurora above and ahead of him,
// teal; a dim violet from the city behind.
const KEY: vec3<f32> = vec3<f32>(0.5, 0.72, 0.48);
const FILL: vec3<f32> = vec3<f32>(-0.7, -0.15, 0.45);

// The threads' colour as they cool, from white-hot to a violet ember.
fn cool(age_in: f32) -> vec3<f32> {
    let age = clamp(age_in, 0.0, 1.0);
    var ramp = array<vec3<f32>, 7>(
        vec3<f32>(1.0, 1.0, 1.0),
        vec3<f32>(1.0, 0.902, 0.918),
        vec3<f32>(1.0, 0.69, 0.741),
        vec3<f32>(0.941, 0.392, 0.471),
        vec3<f32>(0.784, 0.188, 0.298),
        vec3<f32>(0.541, 0.118, 0.267),
        vec3<f32>(0.243, 0.094, 0.275),
    );
    let x = age * 6.0;
    let i = min(i32(floor(x)), 5);
    return mix(ramp[i], ramp[i + 1], x - f32(i));
}

// One thread pulled back by the wind from `root`: its light at `q`. A
// ribbon cools from its root to its tip; a streamer is crimson where it
// leaves the body, white-hot a third of the way out, then cools to violet.
fn strand(q: vec2<f32>, root: vec2<f32>, reach: f32, rise: f32, amplitude: f32, phase: f32,
          width: f32, t: f32, jolt: f32, hpx: f32, ribbon: bool) -> vec3<f32> {
    let s = (root.x - q.x) / reach;
    if (s < 0.0 || s > 1.0) {
        return vec3<f32>(0.0);
    }
    let speed = 1.3 + phase * 0.13;
    var wave = sin(s * 5.0 - t * speed + phase) * amplitude + sin(s * 11.0 - t * speed * 1.8 + phase * 2.0) * amplitude * 0.35;
    var slope = cos(s * 5.0 - t * speed + phase) * amplitude * 5.0;
    // The jolt: fast, ragged lashes, jerking from one shape to the next.
    let jerk = noise(vec2<f32>(floor(t * 18.0), phase * 3.0)) - 0.5;
    wave += jolt * (sin(s * 19.0 - t * 45.0 + phase) * 0.05 + jerk * 0.16) * (0.3 + s);
    slope += jolt * cos(s * 19.0 - t * 45.0 + phase) * 0.05 * 19.0;
    let y = root.y + s * rise + wave * s;
    let steep = (slope * s + rise) / reach;
    let d = abs(q.y - y) / sqrt(1.0 + steep * steep);
    let w = width * pow(1.0 - s, 0.8) * (1.0 + jolt * 0.6) + hpx * 0.6;
    let core = smoothstep(w, w * 0.25, d);
    let halo = exp(-d / (0.01 + jolt * 0.01)) * (0.25 + jolt * 0.5);
    // The far end breaks into a dotted line of embers.
    let dotted = select(1.0, step(0.5, fract(s * 40.0 - t * 2.0)), s > 0.8);
    var age: f32;
    if (ribbon) {
        age = 0.25 + s * 0.75;
    } else if (s < 0.32) {
        age = 0.7 - s / 0.32 * 0.68;
    } else {
        age = 0.02 + (s - 0.32) / 0.68 * 0.95;
    }
    age -= jolt * 0.3;
    var glow = lin(cool(age)) * (core * 1.4 + halo * 0.6);
    if (ribbon) {
        // The white core down the ribbon's middle.
        glow += lin(cool(s * 0.3)) * smoothstep(w * 0.45, w * 0.1, d) * step(s, 0.7);
    }
    let fade = smoothstep(0.0, 0.03, s) * smoothstep(1.0, 0.85, s) * dotted;
    return glow * fade * (0.9 + 0.1 * sin(t * 3.0 + phase));
}

fn threads(q: vec2<f32>, r: Rig, t: f32, hpx: f32) -> vec3<f32> {
    let jolt = spasm(t);
    // The ribbon off the back of the mask, a thinner strand beside it.
    // Only once the mask is on: it is the mask's.
    var light = vec3<f32>(0.0);
    if (r.masked > 0.0) {
        // It unfurls from the mask, out along its length.
        let grow = smoothstep(0.0, 0.6, since_on(t));
        let root = r.head + vec2<f32>(-0.058, 0.012);
        let unfurled = smoothstep(grow * 0.62 + 0.02, grow * 0.62 - 0.04, root.x - q.x);
        light = strand(q, root, 0.62, 0.06, 0.05, 0.0, 0.009, t, jolt, hpx, true) * unfurled;
        light += strand(q, r.head + vec2<f32>(-0.056, -0.002), 0.4, 0.0, 0.06, 2.1, 0.004, t, jolt, hpx, true) * unfurled;
    }
    // Three long streamers torn from the smoke of his back and shoulder.
    light += strand(q, r.far_shoulder + vec2<f32>(-0.03, 0.01), 0.75, 0.1, 0.06, 4.0, 0.0035, t, jolt, hpx, false);
    light += strand(q, r.chest + vec2<f32>(-0.075, -0.01), 0.6, -0.02, 0.07, 5.7, 0.003, t, jolt, hpx, false);
    light += strand(q, r.far_elbow + vec2<f32>(-0.02, 0.0), 0.45, 0.04, 0.05, 1.3, 0.0028, t, jolt, hpx, false);
    return light;
}

// Lights one part: round where it is thick, rimmed in the aurora's teal
// where its edge faces it, edged in a dark seam elsewhere. The far limbs are
// darker and cooler. Returns the colour (on screen) and how much it covers.
fn shade_part(i: i32, q: vec2<f32>, r: Rig, t: f32, hpx: f32) -> vec4<f32> {
    let d = part(i, q, r, t);
    if (d > hpx * 2.0) {
        return vec4<f32>(0.0);
    }
    let e = 0.0015;
    let g = normalize(vec2<f32>(part(i, q + vec2<f32>(e, 0.0), r, t) - d, part(i, q + vec2<f32>(0.0, e), r, t) - d) + vec2<f32>(1e-6));
    let depth = clamp(-d / 0.03, 0.0, 1.0);
    let n = normalize(vec3<f32>(g * (1.0 - depth * 0.85), depth + 0.08));
    let far = i == 0 || i == 1;
    var base = hex(29.0, 22.0, 46.0);
    if (far) {
        base = hex(22.0, 17.0, 34.0);
    }
    // The wraps round his near forearm and shin.
    if (i == 5) {
        let h = along(q, r.near_elbow, r.near_wrist);
        let band = smoothstep(0.3, 0.45, abs(fract(h * 6.0 + q.y * 20.0) - 0.5) * 2.0) * step(0.3, h) * step(h, 0.92);
        base = mix(base, hex(59.0, 47.0, 92.0), band * step(segment(q, r.near_elbow, r.near_wrist), 0.03));
    }
    if (i == 3) {
        let h = along(q, r.near_knee, r.near_ankle);
        let band = smoothstep(0.3, 0.45, abs(fract(h * 7.0 - q.x * 20.0) - 0.5) * 2.0) * step(0.45, h) * step(h, 0.92);
        base = mix(base, hex(59.0, 47.0, 92.0), band * step(segment(q, r.near_knee, r.near_ankle), 0.04));
    }
    let key = normalize(KEY);
    let fill = normalize(FILL);
    var col = base * (vec3<f32>(0.4) + 0.55 * max(dot(n, key), 0.0) * vec3<f32>(0.6, 1.3, 1.15) + 0.35 * max(dot(n, fill), 0.0) * vec3<f32>(1.1, 0.8, 1.6));
    // The round forms of the torso: a seam where the chest meets the belly.
    if (i == 2) {
        let lean = atan2(r.chest.x - r.pelvis.x, r.chest.y - r.pelvis.y);
        let chest = ellipse(rotate(q - r.chest, lean), vec2<f32>(0.084 + 0.004 * r.breath, 0.07));
        let below = step(q.y, r.chest.y) * smoothstep(0.0, -0.01, d);
        col = mix(col, hex(20.0, 16.0, 25.0), exp(-abs(chest) / 0.003) * below * 0.8);
        col += hex(84.0, 67.0, 126.0) * exp(-abs(chest + 0.004) / 0.002) * below * 0.35;
    }
    let facing = max(dot(g, normalize(KEY.xy)), 0.0);
    let rim = exp(min(d, 0.0) / 0.0028) * pow(facing, 1.5) * select(1.0, 0.35, far);
    col += hex(120.0, 255.0, 205.0) * rim * 0.9;
    // The dark outline on the sides away from the light.
    let seam = exp(min(d, 0.0) / (hpx * 1.6 + 0.0008)) * (1.0 - facing);
    col = mix(col, select(hex(20.0, 16.0, 25.0), hex(8.0, 7.0, 13.0), far), seam * 0.85);
    if (far) {
        col *= vec3<f32>(0.75, 0.78, 0.9);
    }
    return vec4<f32>(col, smoothstep(hpx * 0.7, -hpx * 0.7, d));
}

// The carved obsidian mask, its planes by hand, the eye slit burning.
fn mask(q: vec2<f32>, r: Rig, t: f32, hpx: f32) -> vec4<f32> {
    let c = rotate(q - r.mask_at, -r.mask_turn);
    let face = face_shape(c);
    // On his face, the hood's rim curves back over its edge; in his hand, it
    // is a shell, open behind.
    let opening = select(c.x + 0.01, c.x + 0.006 - 5.0 * c.y * c.y, r.masked > 0.0);
    let cover = smoothstep(hpx, -hpx, face) * smoothstep(-hpx, hpx, opening);
    if (cover <= 0.0) {
        return vec4<f32>(0.0);
    }
    // The ridge between the side of the face and its front.
    let ridge = 0.036 + 2.0 * c.y * c.y;
    var col = mix(hex(26.0, 34.0, 68.0), hex(42.0, 56.0, 98.0), smoothstep(-0.01, 0.025, c.x));
    col = mix(col, hex(74.0, 94.0, 158.0), smoothstep(0.03, 0.05, c.y) * 0.8);
    col = mix(col, hex(12.0, 14.0, 28.0), smoothstep(ridge - 0.001, ridge + 0.002, c.x));
    col = mix(col, hex(60.0, 76.0, 134.0), exp(-abs(c.x - ridge) / 0.0018) * 0.9);
    // The shadow under the brow.
    col = mix(col, hex(2.0, 2.0, 7.0), smoothstep(0.004, 0.0, abs(c.y - 0.012)) * step(-0.004, c.x) * 0.85);
    // The hood's rim.
    col = mix(col, hex(20.0, 16.0, 25.0), exp(-opening / 0.003) * 0.9);
    // Glints: one on the forehead, one sliding down the ridge of the nose.
    col += hex(232.0, 236.0, 255.0) * exp(-length(c - vec2<f32>(0.008, 0.038)) / 0.0025) * 0.8;
    let slide = fract(t * 0.35);
    let sy = 0.045 - slide * 0.09;
    let on_ridge = vec2<f32>(0.036 + 2.0 * sy * sy, sy);
    col += hex(232.0, 236.0, 255.0) * exp(-length(c - on_ridge) / 0.003) * smoothstep(0.0, 0.1, slide) * smoothstep(1.0, 0.8, slide);
    col += hex(120.0, 255.0, 205.0) * exp(min(face, 0.0) / 0.0025) * smoothstep(0.0, 0.03, c.y) * 0.5;
    // The eye slit and the crack through it, burning brighter in the jolt.
    // Dark until it is on; then it catches.
    let ignite = smoothstep(0.0, 0.25, since_on(t)) * r.masked;
    let flare = (0.8 + 0.2 * sin(t * 1.4) + spasm(t) * 1.2) * ignite + 0.12 * (1.0 - ignite);
    let eye = capsule(c, vec2<f32>(0.004, 0.003), vec2<f32>(0.046, 0.001), 0.0032, 0.0022);
    var crack = segment(c, vec2<f32>(0.024, 0.052), vec2<f32>(0.018, 0.026));
    crack = min(crack, segment(c, vec2<f32>(0.018, 0.026), vec2<f32>(0.026, 0.003)));
    crack = min(crack, segment(c, vec2<f32>(0.022, 0.0), vec2<f32>(0.012, -0.024)));
    crack = min(crack, segment(c, vec2<f32>(0.012, -0.024), vec2<f32>(0.02, -0.05)));
    col = mix(col, hex(200.0, 48.0, 76.0) * flare, smoothstep(0.0018 + hpx, 0.0008, crack));
    col = mix(col, mix(hex(255.0, 154.0, 168.0), vec3<f32>(1.0), 0.3) * flare, smoothstep(hpx, -hpx, eye));
    return vec4<f32>(col, cover);
}

// The specks of the Hub's donning: drawn in to his face as the mask comes to
// it, flung off it as the eye catches.
fn specks(q: vec2<f32>, r: Rig, t: f32, hpx: f32) -> vec3<f32> {
    let eye = r.head + vec2<f32>(0.03, 0.002);
    let k = t - title.woke.x;
    let on = since_on(t);
    if (k < 0.0 || on > 1.2) {
        return vec3<f32>(0.0);
    }
    var light = vec3<f32>(0.0);
    for (var i = 0; i < 28; i++) {
        let fi = f32(i);
        let h = hash22(vec2<f32>(fi, 11.0));
        let tint = cool(0.1 + 0.6 * h.y);
        var at: vec2<f32>;
        var strength: f32;
        if (on < 0.0) {
            // Gathering: spiralling in from up to a head's width or three off.
            let start = 0.2 + h.x * 0.3;
            let v = clamp((k - start) / (title.woke.y - start), 0.0, 1.0);
            let angle = h.x * TAU + v * 2.5;
            at = eye + vec2<f32>(cos(angle), sin(angle)) * (0.04 + 0.2 * h.y) * (1.0 - v);
            strength = smoothstep(0.0, 0.2, v) * step(v, 0.999);
        } else {
            // Bursting off, slowing as they go, fading.
            let life = 0.5 + 0.7 * h.y;
            let u = clamp(on / life, 0.0, 1.0);
            let angle = h.x * TAU;
            let reach = (0.12 + 0.25 * fract(h.x * 7.3)) * (1.0 - pow(1.0 - u, 3.0));
            at = eye + vec2<f32>(cos(angle), sin(angle)) * reach;
            strength = (1.0 - u) * step(u, 0.999);
        }
        let d = length(q - at);
        light += lin(tint) * (smoothstep(0.0035 + hpx, 0.001, d) + exp(-d / 0.006) * 0.3) * strength;
    }
    return light;
}

// ---------------------------------------------------------------- the scene

// Small round motes on a grid of cells, each holding at most one, carried
// along by `drift` per second.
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

// Lays colour `c` (as on screen), `a` opaque, over what is drawn.
fn over(acc: vec4<f32>, c: vec3<f32>, a: f32) -> vec4<f32> {
    return vec4<f32>(lin(c) * a + acc.rgb * (1.0 - a), a + acc.a * (1.0 - a));
}

// Adds light (as on screen) to what is drawn.
fn glow(acc: vec4<f32>, c: vec3<f32>) -> vec4<f32> {
    return vec4<f32>(acc.rgb + lin(c), acc.a);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let size = in.size;
    let aspect = size.x / size.y;
    let p = vec2<f32>((in.uv.x - 0.5) * aspect, 0.5 - in.uv.y);
    let px = 1.0 / size.y;
    let t = globals.time;
    // He sits a fifth of the way across a 16:9 frame, which wider windows
    // only widen around.
    let frame = min(aspect, 16.0 / 9.0);
    let seat = vec2<f32>(-frame * 0.5 + frame * 0.2, ROOF_Y);
    let q = (p - seat) / HERO_SCALE;
    let hpx = px / HERO_SCALE;

    var acc = vec4<f32>(0.0);

    // Stars over the city's sky, twinkling.
    let cell = 0.014;
    let id = floor(p / cell);
    let h = hash12(id + 17.0);
    if (h > 0.95) {
        let at = (id + hash22(id)) * cell;
        let dist = length(p - at);
        let twinkle = 0.5 + 0.5 * sin(t * (1.2 + 3.0 * h) + h * 80.0);
        acc = glow(acc, vec3<f32>(0.8, 0.9, 1.0) * exp(-dist * dist / (px * px * 1.4)) * twinkle * (h - 0.95) * 14.0 * smoothstep(0.05, 0.3, p.y));
    }

    // The aurora: two curtains rippling and folding, green at their hems,
    // violet where they thin out above, fading before the towers.
    for (var layer = 0; layer < 2; layer++) {
        let fl = f32(layer);
        let x = p.x * (1.0 + fl * 0.4) + fl * 3.0;
        let fold = fbm(vec2<f32>(x * 1.2 + t * 0.025, t * 0.04 + fl));
        let hem = 0.14 + fl * 0.09 + 0.14 * fold + 0.03 * sin(x * 3.0 + t * 0.3);
        let above = p.y - hem;
        let rays = 0.55 + 0.45 * noise(vec2<f32>(x * 60.0 + fold * 30.0, t * 0.4));
        let shape = smoothstep(-0.015, 0.01, above) * exp(-max(above, 0.0) / (0.12 + 0.05 * fl));
        let pulse = 0.75 + 0.25 * sin(t * 0.35 + fl * 2.0 + x * 1.5);
        let tint = mix(vec3<f32>(0.15, 1.0, 0.55), vec3<f32>(0.55, 0.2, 0.9), smoothstep(0.0, 0.22, above));
        let strength = shape * rays * pulse * (0.24 - fl * 0.08) * smoothstep(0.08, 0.26, p.y);
        acc = vec4<f32>(acc.rgb + lin(tint) * strength, acc.a);
        // Its light washing the sky under it.
        acc = vec4<f32>(acc.rgb + lin(vec3<f32>(0.1, 0.5, 0.4)) * exp(-abs(above) / 0.08) * 0.015 * smoothstep(0.0, 0.2, p.y), acc.a);
    }

    // A falling star, now and then.
    let every = 9.0;
    let k = floor(t / every);
    let since = t - k * every;
    if (since < 0.9) {
        let rs = hash22(vec2<f32>(k, 3.0));
        let head = vec2<f32>(-0.2 + rs.x * 0.9, 0.44 - rs.y * 0.08) + vec2<f32>(-0.5, -0.18) * since;
        let dir = normalize(vec2<f32>(-0.5, -0.18));
        let rel = p - head;
        let behind = dot(rel, -dir);
        let off = abs(dot(rel, vec2<f32>(-dir.y, dir.x)));
        let fade = sin(since / 0.9 * 3.14159);
        acc = glow(acc, vec3<f32>(0.85, 0.95, 1.0) * smoothstep(px * 1.5, 0.0, off) * smoothstep(0.12, 0.0, behind) * step(0.0, behind) * fade);
    }

    // Fog drifting through the streets far below.
    let mist = fbm(vec2<f32>(p.x * 2.0 - t * 0.012, p.y * 6.0));
    let low = smoothstep(-0.05, -0.45, p.y);
    acc = over(acc, vec3<f32>(0.05, 0.11, 0.14) * (0.7 + 0.6 * mist), low * smoothstep(0.4, 0.8, mist) * 0.3);

    // The building he sits on: its coping catching the aurora, its face
    // dropping away below, rows of dead windows, a mast on the roof.
    let edge = seat.x + EDGE * HERO_SCALE;
    let coping = ROOF_Y - 0.014;
    let wall_edge = select(edge + 0.006, edge - 0.004, p.y < coping);
    let building = smoothstep(ROOF_Y + px, ROOF_Y - px, p.y) * smoothstep(wall_edge + px, wall_edge - px, p.x);
    if (building > 0.0) {
        var wall = hex(12.0, 16.0, 24.0) * (0.75 + 0.5 * fbm(p * vec2<f32>(40.0, 60.0)));
        let wx = fract((p.x - edge) / 0.06);
        let wy = fract((p.y - coping) / 0.075);
        let window = step(0.2, wx) * step(wx, 0.72) * step(0.25, wy) * step(wy, 0.8) * step(p.y, coping - 0.03);
        wall = mix(wall, hex(6.0, 8.0, 13.0), window * 0.6);
        // A window still lit here and there, flickering.
        let lit_id = floor(vec2<f32>((p.x - edge) / 0.06, (p.y - coping) / 0.075));
        let lit = step(0.96, hash12(lit_id + 3.0)) * window * (0.6 + 0.4 * sin(t * 1.3 + hash12(lit_id) * 20.0));
        wall = mix(wall, hex(200.0, 140.0, 80.0) * 0.35, lit);
        // The coping, rimmed in teal along its top and its outer edge.
        wall = mix(wall, hex(18.0, 22.0, 32.0), step(coping, p.y));
        wall += hex(120.0, 255.0, 205.0) * exp(-max(ROOF_Y - p.y, 0.0) / 0.0025) * 0.45;
        wall += hex(120.0, 255.0, 205.0) * exp(-max(wall_edge - p.x, 0.0) / 0.003) * 0.25 * smoothstep(-0.2, ROOF_Y, p.y);
        // Darker down the face, where the aurora does not reach.
        wall *= mix(0.45, 1.0, smoothstep(-0.5, ROOF_Y, p.y));
        acc = over(acc, wall, building);
    }
    let mast_x = seat.x - 0.24;
    let mast = segment(p, vec2<f32>(mast_x, ROOF_Y), vec2<f32>(mast_x + 0.015, ROOF_Y + 0.26));
    acc = over(acc, hex(10.0, 12.0, 18.0), smoothstep(0.003 + px, 0.003, mast));
    let tip = length(p - vec2<f32>(mast_x + 0.015, ROOF_Y + 0.265));
    let blink = pow(0.5 + 0.5 * sin(t * 1.6), 6.0);
    acc = glow(acc, vec3<f32>(1.0, 0.15, 0.12) * (exp(-tip / 0.004) * 1.2 + exp(-tip / 0.03) * 0.3) * blink);

    // The hero: his threads behind him, then his parts from the farthest to
    // the nearest, the mask over the head.
    if (q.x > -0.9 && q.x < 0.36 && q.y > -0.3 && q.y < 0.6) {
        let r = pose(t);
        acc = vec4<f32>(acc.rgb + threads(q, r, t, hpx), acc.a);
        if (q.x > -0.2 && q.y > -0.24 && q.y < 0.56) {
            // Premultiplied, on screen.
            var hero = vec3<f32>(0.0);
            var cover = 0.0;
            for (var i = 0; i < 6; i++) {
                let s = shade_part(i, q, r, t, hpx);
                hero = s.rgb * s.a + hero * (1.0 - s.a);
                cover = s.a + cover * (1.0 - s.a);
            }
            // The mask over all of him: in his lap, in his hand, on his face.
            let m = mask(q, r, t, hpx);
            hero = m.rgb * m.a + hero * (1.0 - m.a);
            cover = m.a + cover * (1.0 - m.a);
            if (cover > 0.0) {
                acc = over(acc, hero / cover, cover);
            }
            // The eye's light spills past the mask.
            let c = q - r.head;
            let spill = exp(-length((c - vec2<f32>(0.03, 0.002)) * vec2<f32>(0.6, 1.4)) / 0.014);
            acc = glow(acc, hex(255.0, 60.0, 90.0) * spill * (0.35 + spasm(t) * 0.6) * r.masked * smoothstep(0.0, 0.25, since_on(t)));
        }
        acc = glow(acc, specks(q, r, t, hpx));
    }

    // Embers shed off him, drifting back on the wind.
    let shed = motes(q * vec2<f32>(1.0, 1.6), t, 0.06, vec2<f32>(-0.05, 0.012), 0.12, 0.0022, 31.0)
        * smoothstep(-0.7, -0.05, q.x) * smoothstep(0.1, -0.05, q.x) * smoothstep(0.05, 0.25, q.y) * smoothstep(0.55, 0.35, q.y);
    acc = glow(acc, hex(240.0, 100.0, 120.0) * shed * 0.8);

    // Snow, sparse, in two depths, swaying as it falls.
    for (var layer = 0; layer < 2; layer++) {
        let fl = f32(layer);
        let sway = vec2<f32>(sin(t * 0.3 + fl) * 0.01, 0.0);
        let snow = motes(p + sway, t, 0.06 + fl * 0.04, vec2<f32>(-0.01 - fl * 0.006, -0.02 - fl * 0.015), 0.12, 0.0012 + fl * 0.0011, fl * 5.0);
        acc = glow(acc, vec3<f32>(0.75, 0.85, 0.9) * snow * (0.45 + fl * 0.15));
    }

    // The corners darken.
    let vignette = clamp(0.5 * pow(length(p / vec2<f32>(aspect * 0.62, 0.62)), 2.5), 0.0, 0.8);
    return vec4<f32>(acc.rgb * (1.0 - vignette), vignette + acc.a * (1.0 - vignette));
}
