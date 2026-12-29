// A ball of glass with a liquid that lives: it swirls, its surface leans when it is hit,
// what was just lost stays for a moment as a pale ghost, a barrier is a ring of light.
#import bevy_render::globals::Globals
#import bevy_ui::ui_vertex_output::UiVertexOutput

struct Humour {
    deep: vec4<f32>,
    body: vec4<f32>,
    light: vec4<f32>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> humour: Humour;

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2(0.1031, 0.1137));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

/// One where the noise crosses its middle.
fn thread(p: vec2<f32>) -> f32 {
    return 1.0 - abs(noise(p) * 1.3 + noise(p * 2.1 + 4.0) * 0.7 - 1.0);
}

fn cloud(p: vec2<f32>) -> f32 {
    return noise(p) * 0.52 + noise(p * 2.03 + 11.7) * 0.28 + noise(p * 4.1 + 3.1) * 0.20;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let solid = in.border_widths.x;
    let level = in.border_widths.y;
    let ghost = in.border_widths.z;
    let lean = in.border_widths.w;
    let barrier = in.border_radius.x;
    let pulse = in.border_radius.y;
    let seed = in.border_radius.z;
    let surge = in.border_radius.w;

    let p = in.uv * 2.0 - 1.0; // y grows downwards
    let r = length(p);
    let px = 2.0 / in.size.x;
    if r > 1.0 + px {
        return vec4(0.0);
    }
    let t = globals.time + seed * 17.0;
    let z = sqrt(max(1.0 - r * r, 0.0));
    let ball = 1.0 - smoothstep(1.0 - 1.5 * px, 1.0 + 0.5 * px, r);

    // The surface: an ellipse, because the eye looks a little from above.
    let calm = mix(1.02, -1.02, clamp(level, 0.0, 1.0));
    let ripple = (sin(p.x * 5.3 + t * 1.7) * 0.012 + sin(p.x * 11.0 - t * 2.9) * 0.006) * (1.0 + 4.0 * abs(lean));
    let top = calm + ripple + lean * p.x * 0.5;
    let wide = sqrt(max(1.0 - calm * calm, 0.0));
    let bow = wide * 0.15 * sqrt(max(1.0 - pow(p.x / max(wide, 0.001), 2.0), 0.0));
    let front = top + bow; // the near rim of the surface
    let back = top - bow;
    let filled = smoothstep(-px, px, p.y - front) * step(0.004, level);
    let lid = smoothstep(-px, px, p.y - back) * (1.0 - filled) * step(0.004, level) * step(abs(p.x), wide);

    // The body: two sheets of smoke at different depths turn against each other, and
    // threads of light run through them.
    let bulge = p / (0.48 + 0.72 * z);
    let drift = vec2(t * 0.045, -t * 0.065);
    let warp = vec2(cloud(bulge * 1.4 + drift), cloud(bulge * 1.4 - drift.yx + 5.2)) - 0.5;
    let behind = cloud(bulge * 1.25 + warp * 1.7 - drift * 0.6 + 3.0);
    let swirl = cloud(bulge * 2.5 + warp * 2.7 + drift * 1.3);
    let threads = pow(thread(bulge * 1.9 + warp * 3.3 - drift), 7.0) * 0.75
        + pow(thread(bulge * 4.3 + warp * 4.4 + drift * 1.7 + 9.0), 10.0) * 0.45;
    let core = exp(-2.1 * dot(p - vec2(-0.06, 0.20), p - vec2(-0.06, 0.20)));
    let beat = 1.0 + pulse * 0.75 * pow(0.5 + 0.5 * sin(t * 5.2), 2.0) + surge * 0.8;
    let thick = smoothstep(0.30, 0.74, behind * 0.55 + swirl * 0.45);
    var liquid = mix(humour.deep.rgb, humour.body.rgb, thick * (0.45 + 0.75 * core));
    liquid += humour.light.rgb * (threads * (0.05 + 0.62 * core * z) + core * thick * 0.10);
    liquid *= mix(0.03, 1.0, pow(z, 0.95)) * beat;
    // Deeper is darker, right under the surface it is lit.
    let depth = p.y - front;
    liquid *= mix(1.30, 0.62, clamp(depth * 0.62, 0.0, 1.0));
    liquid += humour.light.rgb * (exp(-max(depth, 0.0) * 34.0) * 0.50 + exp(-max(depth, 0.0) * 7.0) * 0.07) * z;
    // Sparks that rise.
    for (var k = 0; k < 5; k++) {
        let f = f32(k);
        let life = fract(t * (0.09 + 0.021 * f) + f * 0.37);
        let at = vec2(sin(f * 2.4 + t * 0.35) * 0.45 * (1.0 - life * 0.4), 0.95 - life * 1.7);
        let glow = exp(-dot(p - at, p - at) * 900.0) * sin(life * 3.1416);
        liquid += humour.light.rgb * glow * 0.9;
    }

    // Empty glass: nearly black, a breath of the colour that was in it.
    var rgb = mix(vec3(0.0035, 0.0040, 0.0060), humour.deep.rgb * 0.22, 0.35 + 0.3 * swirl) * mix(0.35, 1.0, z);
    var a = mix(0.80, 0.93, 1.0 - z);
    // The ghost of what was just lost.
    let was = mix(1.02, -1.02, clamp(ghost, 0.0, 1.0)) + bow * 0.6;
    let pale = smoothstep(-0.02, 0.02, p.y - was) * step(level + 0.002, ghost);
    rgb = mix(rgb, (humour.light.rgb * 0.26 + vec3(0.15, 0.12, 0.10)) * (0.30 + 1.1 * swirl) * mix(0.15, 1.0, z), pale * 0.62);
    a = mix(a, 0.95, pale);
    // Looking down onto the surface: dark behind, bright along its rim.
    let across = (p.y - top) / max(bow, 0.001);
    let sheen = humour.body.rgb * (0.32 + 0.30 * across + 0.45 * swirl) + humour.light.rgb * (0.05 + 0.40 * smoothstep(0.72, 1.0, abs(across)));
    rgb = mix(rgb, sheen * mix(0.25, 1.0, z) * beat, lid);
    rgb = mix(rgb, liquid, filled);
    a = mix(a, 1.0, max(lid, filled));

    // The glass itself: shadow of the ring, a small warm window, a cold rim at the right.
    rgb *= mix(1.0, 0.16, smoothstep(0.78, 1.0, r));
    let shade = length(p - vec2(0.10, 0.13));
    rgb *= mix(0.45, 1.0, smoothstep(1.08, 0.80, shade));
    let bend = length(p - vec2(0.02, 0.04));
    let window = smoothstep(0.90, 0.80, bend) * smoothstep(0.66, 0.83, bend) * smoothstep(0.35, 0.92, dot(normalize(p + 0.0001), vec2(-0.55, -0.83)));
    rgb += vec3(1.0, 0.84, 0.64) * window * 0.055;
    let spot = (p - vec2(-0.43, -0.60)) * mat2x2(vec2(0.84, 0.54), vec2(-0.54, 0.84));
    rgb += vec3(1.0, 0.90, 0.76) * exp(-dot(spot * vec2(1.0, 2.4), spot * vec2(1.0, 2.4)) * 120.0) * 0.34;
    let rim = smoothstep(0.88, 0.95, r) * smoothstep(1.0, 0.95, r) * smoothstep(0.35, 1.0, dot(normalize(p + 0.0001), vec2(0.86, -0.36)));
    rgb += vec3(0.16, 0.30, 0.62) * rim * 0.30;

    // The barrier: a ring of light that closes from below.
    if barrier > 0.001 {
        let turn = abs(atan2(p.x, p.y)) / 3.14159;
        let on = smoothstep(barrier + 0.012, barrier - 0.012, turn);
        let shimmer = 0.75 + 0.5 * noise(vec2(atan2(p.y, p.x) * 6.0, t * 1.6));
        let ring = exp(-pow((r - 0.915) * 30.0, 2.0)) + 0.16 * exp(-pow((r - 0.87) * 11.0, 2.0));
        rgb += vec3(1.0, 0.78, 0.44) * ring * on * shimmer * 0.62;
        a = max(a, ring * on);
    }
    return vec4(rgb, a * ball * solid);
}
