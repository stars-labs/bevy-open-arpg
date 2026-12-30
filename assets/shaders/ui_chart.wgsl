// The map of a chapter: round under glass beside the play, or in ink on an old sheet.
// The drawing holds no colours: red the firm pen, green the fine one, blue the ground
// (half is open, more is paved, less is the deep).
#import bevy_render::globals::Globals
#import bevy_ui::ui_vertex_output::UiVertexOutput

@group(0) @binding(1) var<uniform> globals: Globals;
/// Left upper corner and size of the drawing, in metres turned like the camera.
@group(1) @binding(0) var<uniform> land: vec4<f32>;
@group(1) @binding(1) var drawing: texture_2d<f32>;
@group(1) @binding(2) var drawing_sampler: sampler;
@group(1) @binding(3) var seen: texture_2d<f32>;
@group(1) @binding(4) var seen_sampler: sampler;
@group(1) @binding(5) var sheet: texture_2d<f32>;
@group(1) @binding(6) var sheet_sampler: sampler;

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.547);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

// A long sheet is not pulled long: it has one more fold, and beyond a fold the paper comes back.
fn unfolded(at: vec2<f32>, size: vec2<f32>) -> vec2<f32> {
    let leaf = vec2<f32>(textureDimensions(sheet));
    let long = size.y / size.x * leaf.x / leaf.y;
    let way = at.y * 2.52;
    let back = select(select(way - 1.52, 1.76 - way, way < 1.64), way, way < 0.88);
    return vec2(at.x, select(at.y, back, long > 1.5));
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let solid = in.border_widths.x;
    let round_ = in.border_widths.y < 0.5;
    let centre = in.border_widths.zw;
    let half = in.border_radius.x; // metres from the middle to the left edge

    let p = in.uv * 2.0 - 1.0;
    let at = centre + p * vec2(1.0, in.size.y / in.size.x) * half;
    let uv = (at - land.xy) / land.zw;
    // All pictures are read before the first `return`: browsers refuse a shader that does it later.
    let paper = textureSample(sheet, sheet_sampler, unfolded(in.uv, in.size));
    let pen = textureSample(drawing, drawing_sampler, uv).rgb;
    // The edge of what is known runs like ink in paper.
    let run = vec2(noise(at * 0.35), noise(at * 0.35 + 31.0)) - 0.5 + (vec2(noise(at * 1.3 + 5.0), noise(at * 1.3 + 47.0)) - 0.5) * 0.5;
    let known = textureSample(seen, seen_sampler, uv + run * 7.0 / land.zw).r;
    let on_land = step(0.0, uv.x) * step(uv.x, 1.0) * step(0.0, uv.y) * step(uv.y, 1.0);
    let firm = pen.r * on_land;
    let fine = pen.g * on_land;
    let ground = mix(0.5, pen.b, on_land);
    let paved = clamp(ground * 2.0 - 1.0, 0.0, 1.0);
    let deep = clamp(1.0 - ground * 2.0, 0.0, 1.0);

    if round_ {
        let r = length(p);
        let px = 2.0 / in.size.x;
        let mask = 1.0 - smoothstep(1.0 - 1.5 * px, 1.0 + 0.5 * px, r);
        // What lies around the hero is always seen.
        let near = 1.0 - smoothstep(14.0, 21.0, length(at - centre) + (run.x + run.y) * 3.0);
        let s = smoothstep(0.12, 0.75, max(known * on_land, near));
        let grain = noise(at * 0.9) * 0.6 + noise(at * 2.7) * 0.4;
        var rgb = vec3(0.030, 0.0270, 0.0240) * (0.65 + 0.7 * grain);
        rgb = mix(rgb, vec3(0.105, 0.0880, 0.0690) * (0.75 + 0.5 * grain), paved);
        rgb = mix(rgb, vec3(0.0030, 0.0055, 0.0120), deep);
        rgb = mix(rgb, vec3(0.200, 0.168, 0.128), fine * 0.42);
        rgb = mix(rgb, vec3(0.640, 0.530, 0.390), firm * 0.92);
        let dark = vec3(0.0035, 0.0040, 0.0062) * (0.8 + 0.5 * grain);
        rgb = mix(dark, rgb, s);
        // Glass: dark towards the ring, a breath of light from the upper left.
        rgb *= mix(1.0, 0.22, smoothstep(0.70, 1.0, r));
        let gleam = smoothstep(0.55, 0.0, length(p - vec2(-0.42, -0.52))) * smoothstep(1.0, 0.72, r);
        rgb += vec3(0.020, 0.023, 0.030) * gleam;
        return vec4(rgb, mask * mix(0.80, 0.95, s) * solid);
    }

    let s = smoothstep(0.30, 0.62, known);
    let fringe = smoothstep(0.10, 0.40, known) * (1.0 - smoothstep(0.42, 0.85, known));
    let blot = noise(at * 0.12) * 0.6 + noise(at * 0.6) * 0.4;
    var rgb = paper.rgb;
    let ink = paper.rgb * vec3(0.075, 0.058, 0.050);
    rgb *= mix(vec3(1.0), mix(vec3(0.80, 0.77, 0.74), vec3(1.16, 1.14, 1.10), paved) * (0.92 + 0.16 * blot), s);
    rgb = mix(rgb, paper.rgb * vec3(0.17, 0.18, 0.21) * (0.7 + 0.6 * blot), deep * s);
    rgb = mix(rgb, ink, fine * s * 0.72);
    rgb = mix(rgb, ink, firm * s * 0.96);
    rgb = mix(rgb, paper.rgb * 0.42, fringe * on_land * 0.55);
    return vec4(rgb, paper.a * solid);
}
