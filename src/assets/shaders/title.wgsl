// The scene the main menu stands over, laid over the chapter's skyline as it
// pans by: the aurora rippling over it, stars, fog drifting through the
// streets, snow, and on the left the hero sitting on the edge of a rooftop,
// legs hanging over the drop, breathing, looking far off. Bare-faced, he is
// slouched and mostly dust, his mask in his lap under his hand, the wind
// pulling long trails of him off downwind. Once a button wakes the screen he
// takes the mask up and puts it on: the eye catches, light bursts off his
// face, he straightens, and small crimson threads stream off his back edges,
// shedding embers. Begin has him push off the edge and drop out of sight,
// and the screen goes dark.
//
// The hero is one mass of near-black violet smoke, a long and gaunt body
// whose parts are joined in one smooth distance field and lit from a height
// field of the same parts, with a restrained violet rim and a near-black
// outline on the side away from the light.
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
    // z: when Begin had him leap off the roof; far ahead until it does.
    // w: how long after that the screen is dark.
    woke: vec4<f32>,
}

@group(1) @binding(0)
var<uniform> title: Title;

const TAU: f32 = 6.2831853;
// How tall the hero would stand, in window heights.
const HERO_SCALE: f32 = 0.66;
// The top of the roof he sits on.
const ROOF_Y: f32 = -0.06;
// Where the roof ends, past his seat, in his own units.
const EDGE: f32 = 0.17;
// His limbs, in his own units: long, as he is.
const UPPER_ARM: f32 = 0.17;
const FOREARM: f32 = 0.16;
// Where the mask sits on his head once it is on.
const ON_HEAD: vec2<f32> = vec2<f32>(0.002, -0.012);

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
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

fn segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - ba * h);
}

// ---------------------------------------------------------------- the hero
// In his own units (the height he would stand), the origin where he sits on
// the roof's edge, facing right.

struct Rig {
    breath: f32,
    // 0 slouched with his face bare, 1 upright with the mask on.
    upright: f32,
    // 0 on the roof, 1 dropping through the air.
    fall: f32,
    // The way the wind he comes apart in carries him: off to his back on
    // the roof, upward as he drops.
    wind: vec2<f32>,
    pelvis: vec2<f32>,
    waist: vec2<f32>,
    chest: vec2<f32>,
    neck: vec2<f32>,
    skull: vec2<f32>,
    near_shoulder: vec2<f32>,
    near_elbow: vec2<f32>,
    near_wrist: vec2<f32>,
    near_hand: vec2<f32>,
    far_shoulder: vec2<f32>,
    far_elbow: vec2<f32>,
    far_wrist: vec2<f32>,
    far_hand: vec2<f32>,
    near_hip: vec2<f32>,
    near_knee: vec2<f32>,
    near_ankle: vec2<f32>,
    near_toe: vec2<f32>,
    far_hip: vec2<f32>,
    far_knee: vec2<f32>,
    far_ankle: vec2<f32>,
    far_toe: vec2<f32>,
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

// Seconds since Begin had him leap; negative before.
fn since_leap(t: f32) -> f32 {
    return t - title.woke.z;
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

// The elbow of an arm reaching from `shoulder` to `wrist`, bent to `side`
// (1 down and back, -1 down and forward).
fn elbow(shoulder: vec2<f32>, wrist: vec2<f32>, side: f32) -> vec2<f32> {
    let to = wrist - shoulder;
    let d = clamp(length(to), abs(UPPER_ARM - FOREARM) + 0.001, UPPER_ARM + FOREARM - 0.001);
    let dir = normalize(to);
    let a = (UPPER_ARM * UPPER_ARM - FOREARM * FOREARM + d * d) / (2.0 * d);
    let h = sqrt(max(UPPER_ARM * UPPER_ARM - a * a, 0.0));
    return shoulder + dir * a + vec2<f32>(dir.y, -dir.x) * h * side;
}

// A hand at the end of a forearm, curling a little.
fn hand(elbow_at: vec2<f32>, wrist: vec2<f32>, curl: f32) -> vec2<f32> {
    return wrist + rotate(normalize(wrist - elbow_at), curl) * 0.048;
}

// Pointed down and out a little, as a hanging foot falls.
fn toe(knee: vec2<f32>, ankle: vec2<f32>) -> vec2<f32> {
    return ankle + rotate(normalize(ankle - knee), 1.2) * 0.05;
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

    // Taking the mask up from his lap, turning it to him, and putting it on,
    // then the hand back down. He lifts his head to it and straightens as it
    // goes on.
    let k = t - title.woke.x;
    let on_face = title.woke.y;
    let lift = smoothstep(0.0, 0.45, k);
    let bring = smoothstep(0.45, on_face, k);
    let back = smoothstep(on_face + 0.2, on_face + 0.75, k);
    r.upright = smoothstep(0.15, on_face + 0.5, k);
    let slump = 1.0 - r.upright;

    // The trunk: upright, or sunk into itself, the back rounded and the head
    // bowed forward below the line of the shoulders.
    r.pelvis = vec2<f32>(0.0, 0.066);
    r.waist = vec2<f32>(0.012, 0.165) + vec2<f32>(-0.012, -0.03) * slump;
    r.chest = vec2<f32>(0.026 - 0.004 * inhale, 0.285 + 0.009 * inhale) + vec2<f32>(-0.012, -0.055) * slump;
    r.neck = vec2<f32>(0.042, 0.37 + 0.011 * inhale) + vec2<f32>(0.015, -0.068) * slump;
    r.skull = vec2<f32>(0.056, 0.462 + 0.011 * inhale) + vec2<f32>(0.052, -0.08) * slump + look;
    r.skull += vec2<f32>(0.006, 0.01) * bring * (1.0 - back);
    // The shoulders slope away from the neck, well under it.
    r.near_shoulder = r.neck + vec2<f32>(-0.012, -0.056 + 0.003 * inhale) + vec2<f32>(0.012, 0.004) * slump;
    r.far_shoulder = r.neck + vec2<f32>(0.018, -0.05 + 0.003 * inhale) + vec2<f32>(0.01, 0.004) * slump;

    // The near hand rests on his knee, over the mask in his lap.
    let rest = vec2<f32>(0.16, 0.13 + 0.002 * inhale);
    let raised = vec2<f32>(0.21, 0.27);
    let at_face = r.skull + vec2<f32>(0.088, -0.056);
    var wrist = mix(mix(rest, raised, lift), at_face, bring);
    wrist = mix(wrist, rest, back);
    let lying = vec2<f32>(0.098, 0.118 + 0.002 * inhale);
    let held = mix(lying - rest, ON_HEAD - (at_face - r.skull), bring);
    r.masked = step(on_face, k);
    r.mask_at = mix(wrist + held, r.skull + ON_HEAD, r.masked);
    r.mask_turn = mix(mix(1.1, 0.35, lift), 0.0, bring) * (1.0 - r.masked);
    r.near_wrist = wrist;
    var near_curl = mix(-0.9, 0.3, max(bring - back, 0.0));
    // The far arm, propped straight behind him on the roof.
    r.far_wrist = vec2<f32>(-0.07, 0.034);

    // The legs hang over the drop and swing, slowly, out of step.
    var swing_near = 0.07 * sin(t * 0.8);
    var swing_far = 0.07 * sin(t * 0.8 + 2.4);
    r.near_hip = vec2<f32>(0.012, 0.062);
    r.near_knee = vec2<f32>(0.21, 0.072);
    r.far_hip = vec2<f32>(-0.006, 0.068);
    r.far_knee = vec2<f32>(0.19, 0.085);

    // The leap: the hands go down on the coping either side of him, the
    // legs swing back under, he leans out over the street and pushes off,
    // and drops, upright, the wind of his fall pulling him upward.
    let l = since_leap(t);
    let brace = smoothstep(0.0, 0.3, l);
    let push = smoothstep(0.22, 0.48, l);
    let air = smoothstep(0.4, 0.78, l);
    let flight = max(l - 0.42, 0.0);
    r.fall = air;
    r.wind = normalize(mix(vec2<f32>(-1.0, 0.07), vec2<f32>(-0.3, 1.0), air));
    if (l > 0.0) {
        r.waist += vec2<f32>(0.03, -0.005) * brace;
        r.chest += vec2<f32>(0.07, -0.03) * brace;
        r.neck += vec2<f32>(0.09, -0.045) * brace;
        r.skull += vec2<f32>(0.1, -0.06) * brace;
        r.near_shoulder += vec2<f32>(0.075, -0.035) * brace;
        r.far_shoulder += vec2<f32>(0.075, -0.035) * brace;
        r.near_wrist = mix(r.near_wrist, vec2<f32>(0.115, 0.012), brace);
        r.far_wrist = mix(r.far_wrist, vec2<f32>(0.02, 0.012), brace);
        near_curl = mix(near_curl, -0.2, brace);
        swing_near = mix(swing_near, -0.45, brace);
        swing_far = mix(swing_far, -0.4, brace);
    }
    r.near_ankle = r.near_knee + rotate(vec2<f32>(0.014, -0.185), swing_near);
    r.far_ankle = r.far_knee + rotate(vec2<f32>(0.0, -0.185), swing_far);

    if (l > 0.0) {
        // Off the roof: lifted and carried out over the street, then
        // falling.
        let lifted = vec2<f32>(0.13, 0.08) * push + vec2<f32>(0.55 * flight, 0.7 * flight - 3.0 * flight * flight);
        let pitch = mix(-0.5, -0.1, smoothstep(0.45, 1.1, l));
        let seat = r.pelvis;
        // Upright, a little bowed, arms flung up and out, legs trailing.
        let tilt = pitch * air;
        r.pelvis = mix(r.pelvis, seat, air) + lifted;
        r.waist = mix(r.waist, seat + rotate(vec2<f32>(0.01, 0.1), tilt), air) + lifted;
        r.chest = mix(r.chest, seat + rotate(vec2<f32>(0.03, 0.225), tilt), air) + lifted;
        r.neck = mix(r.neck, seat + rotate(vec2<f32>(0.048, 0.31), tilt), air) + lifted;
        r.skull = mix(r.skull, seat + rotate(vec2<f32>(0.07, 0.4), tilt), air) + lifted;
        r.near_shoulder = mix(r.near_shoulder, seat + rotate(vec2<f32>(0.03, 0.295), tilt), air) + lifted;
        r.far_shoulder = mix(r.far_shoulder, seat + rotate(vec2<f32>(0.055, 0.3), tilt), air) + lifted;
        r.near_wrist = mix(r.near_wrist, seat + lifted + rotate(vec2<f32>(-0.1, 0.56), tilt), air);
        r.far_wrist = mix(r.far_wrist, seat + lifted + rotate(vec2<f32>(0.2, 0.54), tilt), air);
        r.near_hip = mix(r.near_hip, seat + rotate(vec2<f32>(0.012, -0.004), tilt), air) + lifted;
        r.far_hip = mix(r.far_hip, seat + rotate(vec2<f32>(-0.006, 0.0), tilt), air) + lifted;
        r.near_knee = mix(r.near_knee, seat + rotate(vec2<f32>(0.07, -0.185), tilt), air) + lifted;
        r.far_knee = mix(r.far_knee, seat + rotate(vec2<f32>(0.01, -0.19), tilt), air) + lifted;
        r.near_ankle = mix(r.near_ankle, seat + rotate(vec2<f32>(0.03, -0.37), tilt), air) + lifted;
        r.far_ankle = mix(r.far_ankle, seat + rotate(vec2<f32>(-0.06, -0.355), tilt), air) + lifted;
        r.mask_at = r.skull + rotate(ON_HEAD, tilt);
        r.mask_turn = tilt;
        near_curl = mix(near_curl, 0.4, air);
    }
    r.near_elbow = elbow(r.near_shoulder, r.near_wrist, 1.0);
    r.near_hand = hand(r.near_elbow, r.near_wrist, near_curl);
    r.far_elbow = elbow(r.far_shoulder, r.far_wrist, mix(-1.0, 1.0, r.fall));
    r.far_hand = hand(r.far_elbow, r.far_wrist, mix(-0.5, 0.3, r.fall));
    r.near_toe = toe(r.near_knee, r.near_ankle);
    r.far_toe = toe(r.far_knee, r.far_ankle);
    return r;
}

// The body as one field: x the distance to its surface, y how far it stands
// out toward the viewer (a soft maximum of its parts, so they swell into
// each other with no seam), z how much of it is the far side's.
struct Field {
    d: f32,
    top: f32,
    sum: f32,
    height: f32,
    far: f32,
}

// How softly the parts' heights meet.
const SOFT: f32 = 0.022;

fn join(f: ptr<function, Field>, d: f32, r: f32, z: f32, far: f32, k: f32) {
    (*f).d = smin((*f).d, d, k);
    let inside = clamp(-d / r, 0.0, 1.0);
    let height = z + r * sqrt(1.0 - (1.0 - inside) * (1.0 - inside)) - max(d, 0.0) * 1.2;
    // Each part's height weighed by how far it stands out: the nearest
    // part wins, and two meeting at the same height blend with no bump.
    if (height > (*f).top) {
        let scale = exp(((*f).top - height) / SOFT);
        (*f).sum = (*f).sum * scale + 1.0;
        (*f).height = (*f).height * scale + height;
        (*f).far = (*f).far * scale + far;
        (*f).top = height;
    } else {
        let w = exp((height - (*f).top) / SOFT);
        (*f).sum += w;
        (*f).height += height * w;
        (*f).far += far * w;
    }
}

// A tapered part from `a` to `b`, standing `za` to `zb` toward the viewer.
fn limb(f: ptr<function, Field>, q: vec2<f32>, a: vec2<f32>, b: vec2<f32>, ra: f32, rb: f32, za: f32, zb: f32, far: f32, k: f32) {
    let pa = q - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    let r = mix(ra, rb, h);
    join(f, length(pa - ba * h) - r, r, mix(za, zb, h), far, k);
}

// The field at `q`: (distance, height, farness).
fn body(q: vec2<f32>, r: Rig) -> vec3<f32> {
    var f: Field;
    f.d = 1.0e3;
    f.top = -1.0e3;
    f.sum = 0.0;
    f.height = 0.0;
    f.far = 0.0;
    // The far leg and arm, behind.
    limb(&f, q, r.far_hip, r.far_knee, 0.046, 0.034, -0.015, -0.03, 1.0, 0.023);
    limb(&f, q, r.far_knee, r.far_ankle, 0.034, 0.015, -0.03, -0.03, 1.0, 0.018);
    limb(&f, q, r.far_ankle, r.far_toe, 0.017, 0.009, -0.03, -0.03, 1.0, 0.015);
    limb(&f, q, r.far_shoulder, r.far_elbow, 0.029, 0.023, -0.012, -0.023, 1.0, 0.033);
    limb(&f, q, r.far_elbow, r.far_wrist, 0.023, 0.012, -0.023, -0.023, 1.0, 0.015);
    limb(&f, q, r.far_wrist, r.far_hand, 0.014, 0.006, -0.023, -0.023, 1.0, 0.012);
    // The trunk: a long chest tapering to the waist, the pelvis, a thin
    // neck, shoulders sloping away from it, the small head.
    limb(&f, q, r.chest, r.waist, 0.064 + 0.002 * r.breath, 0.039, 0.0, 0.0, 0.0, 0.03);
    limb(&f, q, r.waist, r.pelvis, 0.039, 0.052, 0.0, 0.0, 0.0, 0.03);
    limb(&f, q, r.neck, r.chest, 0.024, 0.042, 0.0, 0.0, 0.0, 0.024);
    limb(&f, q, r.neck, r.near_shoulder, 0.022, 0.03, 0.0, 0.004, 0.0, 0.027);
    limb(&f, q, r.neck, r.far_shoulder, 0.021, 0.027, 0.0, -0.008, 0.3, 0.027);
    let tilt = atan2(r.skull.x - r.neck.x, r.skull.y - r.neck.y);
    let skull = ellipse(rotate(q - r.skull, tilt), vec2<f32>(0.054, 0.068));
    join(&f, skull, 0.054, 0.008, 0.0, 0.016);
    // The near leg and arm, in front, growing out of the trunk.
    limb(&f, q, r.near_hip, r.near_knee, 0.047, 0.035, 0.0, 0.015, 0.0, 0.027);
    limb(&f, q, r.near_knee, r.near_ankle, 0.035, 0.015, 0.015, 0.015, 0.0, 0.018);
    limb(&f, q, r.near_ankle, r.near_toe, 0.017, 0.009, 0.015, 0.015, 0.0, 0.015);
    limb(&f, q, r.near_shoulder, r.near_elbow, 0.03, 0.024, 0.02, 0.06, -0.5, 0.04);
    limb(&f, q, r.near_elbow, r.near_wrist, 0.024, 0.012, 0.06, 0.06, -0.5, 0.015);
    limb(&f, q, r.near_wrist, r.near_hand, 0.014, 0.006, 0.06, 0.06, -0.5, 0.012);
    let weight = max(f.sum, 1e-6);
    return vec3<f32>(f.d, f.height / weight, f.far / weight);
}

// The smoke, from near black to a dim violet light.
fn body_ramp(x_in: f32) -> vec3<f32> {
    var ramp = array<vec3<f32>, 7>(
        hex(5.0, 3.0, 9.0),
        hex(9.0, 6.0, 15.0),
        hex(14.0, 9.0, 24.0),
        hex(20.0, 13.0, 34.0),
        hex(27.0, 18.0, 46.0),
        hex(37.0, 24.0, 62.0),
        hex(52.0, 35.0, 86.0),
    );
    let x = clamp(x_in, 0.0, 1.0) * 6.0;
    let i = min(i32(floor(x)), 5);
    return mix(ramp[i], ramp[i + 1], x - f32(i));
}

// Light from above and a little behind him, toward the viewer: the aurora.
const LIGHT: vec3<f32> = vec3<f32>(-0.4, 0.72, 0.56);
const RIM: vec3<f32> = vec3<f32>(0.435, 0.361, 0.682);
const OUTLINE: vec3<f32> = vec3<f32>(0.016, 0.008, 0.035);
const DUST: vec3<f32> = vec3<f32>(0.145, 0.11, 0.243);
const DUST_THIN: vec3<f32> = vec3<f32>(0.11, 0.082, 0.188);

// The grain the smoke is made of, boiling and carried off on the wind.
fn grain(q: vec2<f32>, r: Rig, t: f32) -> f32 {
    // Each octave turned off the others' grid, so no square shows.
    let carried = q - r.wind * t * 0.05;
    return 0.5 * noise(rotate(carried, 0.7) * 340.0 + vec2<f32>(0.0, t * 2.3))
        + 0.3 * noise(rotate(carried, -1.1) * 150.0 - vec2<f32>(t * 0.9, 0.0))
        + 0.2 * noise(rotate(carried, 2.3) * 45.0 + vec2<f32>(t * 0.3, 1.7));
}

// The near-black outline of the mask's eye light: where on him faces it.
fn eye_of(r: Rig) -> vec2<f32> {
    return r.mask_at + rotate(vec2<f32>(0.025, 0.002), r.mask_turn);
}

// The body: its colour (on screen) and how much it covers.
fn shade_body(q: vec2<f32>, r: Rig, t: f32, hpx: f32) -> vec4<f32> {
    let f = body(q, r);
    let bare = 1.0 - r.upright;
    if (f.x > 0.03 + 0.02 * bare) {
        return vec4<f32>(0.0);
    }
    let e = 0.003;
    let fx = body(q + vec2<f32>(e, 0.0), r);
    let fy = body(q + vec2<f32>(0.0, e), r);
    let bx = body(q - vec2<f32>(e, 0.0), r);
    let by = body(q - vec2<f32>(0.0, e), r);
    // Which way out of him the edge faces.
    let outward = normalize(vec2<f32>(fx.x - bx.x, fy.x - by.x) + vec2<f32>(1e-6));
    let slope = vec2<f32>(fx.y - bx.y, fy.y - by.y) / (2.0 * e);
    let n = normalize(vec3<f32>(-slope, 1.0));
    // Where one part of him folds against another, the light hardly gets in.
    let crease = clamp((fx.y + bx.y + fy.y + by.y - 4.0 * f.y) / (e * e) * 0.002, 0.0, 1.0);
    let g = grain(q, r, t);
    // The side the wind pulls at comes apart more.
    let downwind = clamp(dot(outward, r.wind), 0.0, 1.0);

    // Dust at his edges: the grain breaks his outline, coarser downwind and
    // while he is bare. The hands and feet come apart into smoke.
    var crumble = (0.004 + 0.01 * bare) * (1.0 + 1.4 * downwind);
    let ends = max(
        max(exp(-dot(q - r.near_hand, q - r.near_hand) / 0.0009), exp(-dot(q - r.far_hand, q - r.far_hand) / 0.0009)),
        max(exp(-dot(q - r.near_toe, q - r.near_toe) / 0.0009), exp(-dot(q - r.far_toe, q - r.far_toe) / 0.0009)),
    );
    crumble += 0.02 * ends;
    let d = f.x - (g - 0.5) * 2.0 * crumble - ends * 0.006;
    let core = smoothstep(hpx * 0.8, -hpx * 0.8, d);
    // The loose dust round him, thin, catching a little light.
    let loose = smoothstep(0.62, 0.78, g) * exp(-max(f.x, 0.0) / (0.006 + 0.014 * downwind * (0.4 + bare)));
    let dust_cover = max(loose * 0.85 * (1.0 - core), 0.0);

    var light = 0.02 + 0.98 * pow(clamp(dot(n, normalize(LIGHT)), 0.0, 1.0), 1.25) - 0.14 * f.z - 0.2 * crease;
    // Looser dust inside shows as darker pits, more while he is bare.
    light -= (0.05 + 0.12 * bare) * smoothstep(0.42, 0.28, g) * smoothstep(-0.006, -0.02, f.x);
    // His edges lighter where the dust thins.
    light += 0.08 * smoothstep(-0.012, 0.0, f.x);
    light += 0.06 * (g - 0.5);
    // The smoke turning over slowly inside him.
    light += 0.09 * (fbm(q * 22.0 + vec2<f32>(t * 0.05, -t * 0.08)) - 0.5) * (1.0 - smoothstep(-0.004, 0.0, f.x));
    var col = body_ramp(light);

    // The restrained violet rim where his edge faces the light, a touch of
    // the aurora's green over his top edges.
    let facing = clamp(dot(outward, normalize(LIGHT.xy)), 0.0, 1.0);
    let rim = exp(min(f.x, 0.0) / (hpx * 2.4)) * pow(facing, 1.4) * (1.0 - 0.6 * f.z);
    col = mix(col, RIM, rim * 0.38);
    col += hex(120.0, 255.0, 205.0) * rim * 0.05 * smoothstep(0.3, 1.0, outward.y);
    // The eye's light on what faces it, once it has caught.
    let eye = eye_of(r);
    let to_eye = eye - q;
    let ignite = smoothstep(0.0, 0.3, since_on(t)) * r.masked;
    let lit_by_eye = exp(-length(to_eye) / 0.05) * clamp(dot(outward, normalize(to_eye)) * 0.5 + 0.5, 0.0, 1.0);
    col += hex(200.0, 48.0, 76.0) * lit_by_eye * (0.12 + spasm(t) * 0.25) * ignite;
    // The near-black outline on the side away from the light.
    let seam = exp(min(f.x, 0.0) / (hpx * 1.3)) * (1.0 - facing) * (1.0 - 0.5 * rim);
    col = mix(col, OUTLINE, seam * 0.9);

    // Dust caught close to the body takes its dark; farther out it is thin.
    let dust_col = mix(DUST, DUST_THIN, smoothstep(0.0, 0.01, f.x));
    let cover = core + dust_cover;
    return vec4<f32>(mix(dust_col, col, core / max(cover, 1e-4)), clamp(cover, 0.0, 1.0));
}

// Long, thin trails of him dragged downwind: dust where the body stands a
// little way upwind, in streaks.
fn trails(q: vec2<f32>, r: Rig, t: f32, hpx: f32) -> vec4<f32> {
    let bare = 1.0 - r.upright;
    let reach = mix(0.22, 0.42, bare) * (1.0 + 0.6 * r.fall);
    let side = vec2<f32>(r.wind.y, -r.wind.x);
    let along = dot(q, r.wind);
    let across = dot(q, side);
    // Streaks along the wind, sliding with it, and gusts that thin them.
    let streak = smoothstep(0.5 - 0.08 * bare, 0.72, noise(vec2<f32>(along * 9.0 - t * 1.6, across * 150.0)));
    let gust = smoothstep(0.25, 0.65, noise(vec2<f32>(along * 3.0 - t * 0.7, across * 12.0 + t * 0.2)));
    let grit = smoothstep(0.35, 0.7, noise(rotate(q - r.wind * t * 0.05, 0.9) * 260.0));
    if (streak * gust * grit <= 0.0) {
        return vec4<f32>(0.0);
    }
    var trail = 0.0;
    for (var i = 1; i <= 6; i++) {
        let s = f32(i) / 6.0;
        let upwind = q - r.wind * s * reach;
        let d = body(upwind, r).x;
        trail = max(trail, smoothstep(0.004, -0.008, d) * pow(1.0 - s, 1.3));
    }
    let cover = trail * streak * gust * grit * 0.85;
    return vec4<f32>(mix(DUST, DUST_THIN, 0.5), cover);
}

// Motes of him drifting off his back on the wind, cooling as they go.
fn motes_off(q: vec2<f32>, r: Rig, t: f32, hpx: f32) -> vec4<f32> {
    let bare = 1.0 - r.upright;
    let side = vec2<f32>(r.wind.y, -r.wind.x);
    var col = vec3<f32>(0.0);
    var cover = 0.0;
    for (var i = 0; i < 72; i++) {
        let fi = f32(i);
        let h = hash22(vec2<f32>(fi, 5.0));
        // Fewer once he is masked.
        if (fi > mix(30.0, 72.0, bare)) {
            break;
        }
        var source: vec2<f32>;
        let pick = i % 7;
        if (pick == 0) {
            source = r.skull;
        } else if (pick == 1) {
            source = r.neck;
        } else if (pick == 2) {
            source = r.near_shoulder;
        } else if (pick == 3) {
            source = r.chest;
        } else if (pick == 4) {
            source = r.waist;
        } else if (pick == 5) {
            source = r.pelvis;
        } else {
            source = mix(r.near_knee, r.near_ankle, h.y);
        }
        source += r.wind * 0.045 + side * (h.y - 0.5) * 0.06;
        let trips = 0.28 + 0.2 * h.x;
        let u = fract(t * trips + h.x * 7.0);
        let travel = (0.18 + 0.5 * fract(h.y * 13.0)) * (0.7 + 0.6 * bare);
        let at = source + r.wind * u * travel + side * (u * travel * 0.18 + 0.012 * sin(TAU * (u * 2.0 + h.y)));
        let d = q - at;
        let size = hpx * (0.9 + 0.8 * h.y);
        let dot_cover = smoothstep(size, size * 0.3, max(abs(d.x), abs(d.y))) * smoothstep(1.0, 0.7, u) * smoothstep(0.0, 0.05, u);
        let mote = mix(hex(74.0, 58.0, 120.0), hex(31.0, 24.0, 54.0), u);
        col = mote * dot_cover + col * (1.0 - dot_cover);
        cover = dot_cover + cover * (1.0 - dot_cover);
    }
    if (cover <= 0.0) {
        return vec4<f32>(0.0);
    }
    return vec4<f32>(col / cover, cover);
}

// A thread's colour by how far it has cooled: white-hot, through pink and
// crimson, to a violet ember.
fn cool(age_in: f32) -> vec3<f32> {
    let age = clamp(age_in, 0.0, 1.0);
    var ramp = array<vec3<f32>, 8>(
        hex(255.0, 255.0, 255.0),
        hex(255.0, 230.0, 234.0),
        hex(255.0, 176.0, 189.0),
        hex(240.0, 100.0, 120.0),
        hex(200.0, 48.0, 76.0),
        hex(138.0, 30.0, 68.0),
        hex(92.0, 26.0, 78.0),
        hex(62.0, 24.0, 70.0),
    );
    let x = age * 7.0;
    let i = min(i32(floor(x)), 6);
    return mix(ramp[i], ramp[i + 1], x - f32(i));
}

// One small thread pulled off his smoke downwind from `root`, a pixel wide,
// bending and waving with the wind: crimson where it leaves him, a glow
// running down it now and then, cooling to violet and breaking into dots at
// its tip. It sheds embers, which drift on, rising, and cool.
fn thread(q: vec2<f32>, root: vec2<f32>, r: Rig, len: f32, phase: f32, lift: f32, bend: f32,
          t: f32, hpx: f32, grow: f32) -> vec3<f32> {
    let side = vec2<f32>(r.wind.y, -r.wind.x);
    let rel = q - root;
    let along = dot(rel, r.wind);
    let across = dot(rel, side);
    let jolt = spasm(t);
    let loop_t = t / 2.4;
    let trips = 1.0 + f32(i32(phase * 7.0) % 2);
    var light = vec3<f32>(0.0);
    let s = along / len;
    let reach = (0.82 + 0.18 * sin(TAU * (loop_t * 2.0 + phase))) * grow;
    if (s > -0.02 && s < reach + 0.02 && abs(across) < len * 0.7) {
        let wave = sin(TAU * (loop_t * 2.0 - s * 1.4 + phase)) + 0.45 * sin(TAU * (loop_t * 3.1 - s * 2.9 + phase * 1.7))
            + jolt * 1.5 * sin(s * 19.0 - t * 45.0 + phase * 5.0);
        let centre = len * (s * lift + 0.5 * bend * s * s + 0.5 * s * s * wave * 0.55);
        let d = abs(across - centre);
        let core = smoothstep(hpx * (0.85 + jolt), hpx * 0.2, d);
        let halo = exp(-d / (hpx * 2.2)) * 0.22;
        // A pulse of heat running down it once a loop.
        let hot = fract(loop_t * trips + phase * 0.61);
        let off = abs(s - hot * 1.4);
        var age = 0.6 + s * 0.4 - 0.6 * max(1.0 - off / 0.16, 0.0) - jolt * 0.4;
        // The far end breaks into a dotted line.
        let dotted = select(1.0, step(0.45, fract(along / (hpx * 2.6) - t * 6.0)), s > 0.65);
        let fade = smoothstep(-0.02, 0.03, s) * smoothstep(reach + 0.02, reach - 0.04, s) * dotted;
        light += lin(cool(age)) * (core * 1.25 + halo) * fade;
    }
    // The embers it sheds.
    for (var j = 0; j < 3; j++) {
        let fj = f32(j);
        let u = fract(loop_t * trips + phase + fj / 3.0);
        if (u > 0.88 || grow < 0.6) {
            continue;
        }
        let start = (0.3 + 0.6 * fract(fj * 0.37 + phase)) * len;
        let go = (0.2 + 0.18 * fract(fj * 0.61 + phase * 1.3)) * u;
        let at = root + r.wind * (start + go) + side * (start * lift + go * 0.25 + 0.018 * sin(TAU * (u * 1.5 + fj * 0.3 + phase)));
        let d = length(q - at);
        light += lin(cool(0.35 + u * 0.7)) * smoothstep(hpx * 1.2, hpx * 0.3, d) * 1.1;
    }
    return light;
}

// Where a thread leaves him: `back` of the way downwind from `joint`, and
// `up` across it.
fn edge_of(r: Rig, joint: vec2<f32>, back: f32, up: f32) -> vec2<f32> {
    return joint + r.wind * back + vec2<f32>(r.wind.y, -r.wind.x) * up;
}

// None until the mask is on: they are its light running through him, and
// they unfurl from where they leave him once it catches. `behind` picks the
// few off his far arm and leg, which the body hides.
fn threads(q: vec2<f32>, r: Rig, t: f32, hpx: f32, behind: bool) -> vec3<f32> {
    if (r.masked <= 0.0) {
        return vec3<f32>(0.0);
    }
    let grow = smoothstep(0.0, 0.7, since_on(t));
    var light = vec3<f32>(0.0);
    if (behind) {
        light += thread(q, edge_of(r, mix(r.far_shoulder, r.far_elbow, 0.5), 0.028, 0.0), r, 0.2, 0.3, 0.06, 0.2, t, hpx, grow);
        light += thread(q, edge_of(r, r.far_elbow, 0.022, 0.0), r, 0.18, 0.55, 0.14, -0.3, t, hpx, grow);
        light += thread(q, edge_of(r, mix(r.far_knee, r.far_ankle, 0.5), 0.026, 0.0), r, 0.16, 0.8, 0.14, 0.3, t, hpx, grow);
        return light;
    }
    light += thread(q, edge_of(r, r.skull, 0.05, 0.03), r, 0.21, 0.2, 0.34, 0.5, t, hpx, grow);
    light += thread(q, edge_of(r, r.skull, 0.052, -0.025), r, 0.12, 0.7, -0.06, -0.3, t, hpx, grow);
    light += thread(q, edge_of(r, r.neck, 0.026, 0.0), r, 0.16, 0.45, 0.44, 0.6, t, hpx, grow);
    light += thread(q, edge_of(r, r.near_shoulder, 0.034, 0.0), r, 0.23, 0.4, 0.14, -0.6, t, hpx, grow);
    light += thread(q, edge_of(r, mix(r.chest, r.waist, 0.4), 0.055, 0.0), r, 0.11, 0.95, -0.26, 0.4, t, hpx, grow);
    light += thread(q, edge_of(r, r.waist, 0.04, 0.0), r, 0.15, 0.35, -0.16, -0.5, t, hpx, grow);
    light += thread(q, edge_of(r, r.near_elbow, 0.024, 0.0), r, 0.18, 0.9, 0.39, 0.3, t, hpx, grow);
    light += thread(q, edge_of(r, r.pelvis, 0.05, 0.004), r, 0.17, 0.15, 0.24, 0.5, t, hpx, grow);
    light += thread(q, edge_of(r, mix(r.near_knee, r.near_ankle, 0.35), 0.03, 0.0), r, 0.13, 0.5, -0.2, -0.6, t, hpx, grow);
    light += thread(q, edge_of(r, mix(r.near_knee, r.near_ankle, 0.8), 0.018, 0.0), r, 0.1, 0.75, 0.2, 0.2, t, hpx, grow);
    light += thread(q, edge_of(r, mix(r.near_hip, r.near_knee, 0.35), 0.0, 0.04), r, 0.12, 0.62, 0.3, -0.4, t, hpx, grow);
    return light;
}

// White sparks among the threads, now and then.
fn sparks(q: vec2<f32>, r: Rig, t: f32, hpx: f32) -> vec3<f32> {
    if (r.masked <= 0.0) {
        return vec3<f32>(0.0);
    }
    let side = vec2<f32>(r.wind.y, -r.wind.x);
    let grow = smoothstep(0.3, 0.9, since_on(t));
    var light = vec3<f32>(0.0);
    for (var k = 0; k < 10; k++) {
        let fk = f32(k);
        var root: vec2<f32>;
        switch (k % 4) {
            case 0: { root = r.near_shoulder; }
            case 1: { root = r.near_elbow; }
            case 2: { root = r.waist; }
            default: { root = r.skull; }
        }
        let trips = 1.0 + f32(k % 2);
        let u = fract(t / 2.4 * trips + fk * 0.37);
        let at = root + r.wind * (0.045 + u * 0.7) + side * (u * 0.15 + 0.03 * sin(TAU * (u * 2.0 + fk * 0.3)));
        let d = length(q - at);
        let tint = mix(vec3<f32>(1.0), hex(248.0, 180.0, 192.0), smoothstep(0.3, 0.9, u));
        light += lin(tint) * smoothstep(hpx * 1.1, hpx * 0.2, d) * (1.0 - u) * 1.4 * grow;
    }
    return light;
}

// The carved mask's profile.
fn face_shape(c: vec2<f32>) -> f32 {
    var face = ellipse(c - vec2<f32>(0.024, -0.006), vec2<f32>(0.042, 0.058));
    face = smin(face, ellipse(c - vec2<f32>(0.06, -0.014), vec2<f32>(0.01, 0.014)), 0.005);
    face = smin(face, ellipse(c - vec2<f32>(0.046, -0.052), vec2<f32>(0.017, 0.012)), 0.005);
    return face;
}

// The carved obsidian mask, its planes by hand, the eye slit burning.
fn mask(q: vec2<f32>, r: Rig, t: f32, hpx: f32) -> vec4<f32> {
    let c = rotate(q - r.mask_at, -r.mask_turn);
    let face = face_shape(c);
    // On his face, its back edge sinks into the smoke of his head; in his
    // hand, it is a shell, open behind.
    let opening = select(c.x + 0.01, c.x + 0.012 - 3.5 * c.y * c.y, r.masked > 0.0);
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
    // Its back edge, shadowed by the smoke it sits in.
    col = mix(col, OUTLINE, exp(-opening / 0.004) * 0.85);
    // Its rim, dark against the sky.
    col = mix(col, hex(8.0, 9.0, 20.0), exp(face / (hpx * 1.2)) * 0.7);
    // Glints: one on the forehead, one sliding down the ridge of the nose.
    col += hex(232.0, 236.0, 255.0) * exp(-length(c - vec2<f32>(0.008, 0.038)) / 0.0025) * 0.8;
    let slide = fract(t * 0.35);
    let sy = 0.045 - slide * 0.09;
    let on_ridge = vec2<f32>(0.036 + 2.0 * sy * sy, sy);
    col += hex(232.0, 236.0, 255.0) * exp(-length(c - on_ridge) / 0.003) * smoothstep(0.0, 0.1, slide) * smoothstep(1.0, 0.8, slide);
    col += hex(120.0, 255.0, 205.0) * exp(min(face, 0.0) / 0.0025) * smoothstep(0.0, 0.03, c.y) * 0.3;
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
    let eye = eye_of(r);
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

// Adds light already linear to what is drawn.
fn add(acc: vec4<f32>, light: vec3<f32>) -> vec4<f32> {
    return vec4<f32>(acc.rgb + light, acc.a);
}

// The building he sits on, at `p`, its roof's edge at `edge`: its colour
// (on screen) and how much it covers.
fn building(p: vec2<f32>, edge: f32, seat: vec2<f32>, px: f32, t: f32, sitting: f32) -> vec4<f32> {
    let coping = ROOF_Y - 0.016;
    // The coping juts out a little past the face of the wall.
    let wall_edge = select(edge + 0.007, edge - 0.004, p.y < coping);
    let cover = smoothstep(ROOF_Y + px, ROOF_Y - px, p.y) * smoothstep(wall_edge + px, wall_edge - px, p.x);
    if (cover <= 0.0) {
        return vec4<f32>(0.0);
    }
    // Weathered concrete: mottled, streaked down by years of rain.
    let rain = noise(vec2<f32>(p.x * 260.0, p.y * 4.0)) * 0.6 + noise(vec2<f32>(p.x * 90.0, p.y * 1.5)) * 0.4;
    var wall = hex(14.0, 18.0, 27.0) * (0.78 + 0.4 * fbm(p * vec2<f32>(40.0, 60.0))) * (0.85 + 0.3 * rain);
    // Its floors and panels.
    let floor_y = fract((p.y - coping) / 0.075);
    let panel_x = fract((p.x - edge) / 0.06);
    wall *= 1.0 - 0.25 * exp(-abs(floor_y - 0.08) / 0.01);
    let wx = panel_x;
    let wy = floor_y;
    let below = step(p.y, coping - 0.03);
    // Windows: a frame round a recess, the glass taking the sky's light at
    // its top, mullions across.
    let window = step(0.2, wx) * step(wx, 0.72) * step(0.25, wy) * step(wy, 0.8) * below;
    let frame = step(0.17, wx) * step(wx, 0.75) * step(0.22, wy) * step(wy, 0.83) * below * (1.0 - window);
    wall = mix(wall, wall * 1.35 + hex(6.0, 8.0, 12.0), frame);
    var glass = hex(5.0, 7.0, 12.0) + hex(20.0, 60.0, 56.0) * smoothstep(0.5, 0.8, wy) * 0.35;
    let mullion = step(abs(wx - 0.46), 0.012) + step(abs(wy - 0.55), 0.015);
    glass = mix(glass, hex(10.0, 12.0, 18.0), clamp(mullion, 0.0, 1.0));
    // A window still lit here and there, flickering, curtained.
    let lit_id = floor(vec2<f32>((p.x - edge) / 0.06, (p.y - coping) / 0.075));
    let is_lit = step(0.955, hash12(lit_id + 3.0));
    let flicker = 0.75 + 0.25 * sin(t * 1.3 + hash12(lit_id) * 20.0);
    let curtain = 0.6 + 0.4 * smoothstep(0.3, 0.7, noise(vec2<f32>(wx * 18.0, hash12(lit_id) * 9.0)));
    glass = mix(glass, hex(220.0, 150.0, 84.0) * 0.42 * curtain * flicker, is_lit * (1.0 - clamp(mullion, 0.0, 1.0) * 0.7));
    wall = mix(wall, glass, window);
    // Under each sill, a stain.
    wall *= 1.0 - 0.2 * step(0.2, wx) * step(wx, 0.72) * smoothstep(0.25, 0.0, wy) * below * rain;
    // The coping: a slab with a bevel catching the aurora along its top and
    // a drip line of shadow under it.
    let on_coping = step(coping, p.y);
    wall = mix(wall, hex(22.0, 26.0, 37.0) * (0.85 + 0.3 * fbm(p * vec2<f32>(120.0, 30.0))), on_coping);
    wall *= 1.0 - 0.55 * exp(-max(coping - p.y, 0.0) / 0.006) * (1.0 - on_coping);
    wall += hex(120.0, 255.0, 205.0) * exp(-max(ROOF_Y - p.y, 0.0) / 0.0022) * 0.42;
    wall += hex(120.0, 255.0, 205.0) * exp(-max(wall_edge - p.x, 0.0) / 0.003) * 0.22 * smoothstep(-0.2, ROOF_Y, p.y);
    // A drainpipe down the corner, round, its brackets every floor.
    let pipe_x = edge - 0.016;
    let pipe = smoothstep(0.0055, 0.0045, abs(p.x - pipe_x)) * step(p.y, coping);
    let round_lit = 0.6 + 0.6 * smoothstep(0.005, -0.004, p.x - pipe_x - 0.001);
    let bracket = step(abs(floor_y - 0.5), 0.04) * smoothstep(0.009, 0.007, abs(p.x - pipe_x));
    wall = mix(wall, hex(16.0, 19.0, 28.0) * round_lit, clamp(pipe + bracket, 0.0, 1.0));
    // He shades the coping where he sits, until he has gone.
    let contact = exp(-length((p - seat) * vec2<f32>(1.0, 3.5)) / 0.045) * on_coping * sitting;
    wall *= 1.0 - 0.6 * contact;
    // The light of the lit windows bleeding onto the wall round them.
    let near_id = floor(vec2<f32>((p.x - edge) / 0.06, (p.y - coping) / 0.075));
    let centre = (near_id + vec2<f32>(0.46, 0.52)) * vec2<f32>(0.06, 0.075) + vec2<f32>(edge, coping);
    wall += hex(220.0, 150.0, 84.0) * step(0.955, hash12(near_id + 3.0)) * exp(-length(p - centre) / 0.03) * 0.06 * (1.0 - window) * below;
    // Darker down the face, where the aurora does not reach.
    wall *= mix(0.42, 1.0, smoothstep(-0.5, ROOF_Y, p.y));
    return vec4<f32>(wall, cover);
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

    // The building he sits on.
    let leap = since_leap(t);
    let sitting = 1.0 - smoothstep(0.3, 0.6, leap);
    let b = building(p, seat.x + EDGE * HERO_SCALE, seat, px, t, sitting);
    if (b.a > 0.0) {
        acc = over(acc, b.rgb, b.a);
    }

    // The hero: the threads off his far side and the dust he trails, his
    // body, the mask over it, then the threads, motes and sparks in front.
    let r = pose(t);
    let near = length((q - r.chest) * vec2<f32>(1.0, 0.8));
    if (near < 1.1) {
        acc = add(acc, threads(q, r, t, hpx, true));
        if (near < 0.75) {
            let tr = trails(q, r, t, hpx);
            if (tr.a > 0.0) {
                acc = over(acc, tr.rgb, tr.a);
            }
        }
        if (near < 0.5) {
            // Premultiplied, on screen.
            let s = shade_body(q, r, t, hpx);
            var hero = s.rgb * s.a;
            var cover = s.a;
            // The mask over all of him: in his lap, in his hand, on his face.
            let m = mask(q, r, t, hpx);
            hero = m.rgb * m.a + hero * (1.0 - m.a);
            cover = m.a + cover * (1.0 - m.a);
            if (cover > 0.0) {
                acc = over(acc, hero / cover, cover);
            }
            // The eye's light spills past the mask.
            let c = rotate(q - eye_of(r), -r.mask_turn);
            let spill = exp(-length(c * vec2<f32>(0.6, 1.4)) / 0.014);
            acc = glow(acc, hex(255.0, 60.0, 90.0) * spill * (0.35 + spasm(t) * 0.6) * r.masked * smoothstep(0.0, 0.25, since_on(t)));
        }
        let mo = motes_off(q, r, t, hpx);
        if (mo.a > 0.0) {
            acc = over(acc, mo.rgb, mo.a);
        }
        acc = add(acc, threads(q, r, t, hpx, false));
        acc = add(acc, sparks(q, r, t, hpx));
        acc = add(acc, specks(q, r, t, hpx));
    }

    // Snow, sparse, in two depths, swaying as it falls.
    for (var layer = 0; layer < 2; layer++) {
        let fl = f32(layer);
        let sway = vec2<f32>(sin(t * 0.3 + fl) * 0.01, 0.0);
        let snow = motes(p + sway, t, 0.06 + fl * 0.04, vec2<f32>(-0.01 - fl * 0.006, -0.02 - fl * 0.015), 0.12, 0.0012 + fl * 0.0011, fl * 5.0);
        acc = glow(acc, vec3<f32>(0.75, 0.85, 0.9) * snow * (0.45 + fl * 0.15));
    }

    // The corners darken.
    let vignette = clamp(0.5 * pow(length(p / vec2<f32>(aspect * 0.62, 0.62)), 2.5), 0.0, 0.8);
    var result = vec4<f32>(acc.rgb * (1.0 - vignette), vignette + acc.a * (1.0 - vignette));
    // Once he has dropped out of sight, the screen goes dark.
    let dark = smoothstep(title.woke.w - 0.45, title.woke.w - 0.05, leap);
    result = vec4<f32>(result.rgb * (1.0 - dark), mix(result.a, 1.0, dark));
    return result;
}
