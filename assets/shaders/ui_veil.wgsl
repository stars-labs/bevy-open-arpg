// Over the whole picture: the dark at the edges when life runs out, where a wound came
// from, and the night that falls over the world under a page.
#import bevy_render::globals::Globals
#import bevy_ui::ui_vertex_output::UiVertexOutput

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> tint: vec4<f32>;

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.547);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

fn wound(p: vec2<f32>, way: f32, much: f32) -> f32 {
    let to = vec2(cos(way), sin(way));
    let along = dot(normalize(p + 0.0001), to);
    let far = length(p);
    let ragged = noise(vec2(atan2(p.y, p.x) * 9.0, far * 5.0)) * 0.22;
    return smoothstep(0.70, 0.98, along) * smoothstep(0.62 + ragged, 1.12, far) * much;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let solid = in.border_widths.x;
    let low = in.border_widths.y;
    let dark = in.border_radius.z;
    let p = (in.uv * 2.0 - 1.0) * vec2(1.0, 1.0);
    let far = length(p * vec2(0.86, 0.94));
    let t = globals.time;

    // Night under a page: deepest at the edges, open where the hero stands for the picture.
    let open = in.border_radius.w;
    let stage = (in.uv - vec2(floor(open) / 100.0, fract(open))) * vec2(in.size.x / in.size.y, 1.0);
    let light = step(0.001, open) * smoothstep(0.62, 0.16, length(stage * vec2(1.25, 0.86)));
    let night = dark * (0.62 + 0.30 * smoothstep(0.3, 1.2, far)) * (1.0 - 0.93 * light);

    // Low life: blood creeps in from the edges with the beat of the heart.
    let beat = 0.5 + 0.5 * pow(0.5 + 0.5 * sin(t * 5.2), 3.0);
    let ragged = noise(p * 3.5 + vec2(0.0, t * 0.06)) * 0.30 + noise(p * 11.0) * 0.10;
    let creep = smoothstep(1.20 - 0.38 * low, 1.42, far + ragged * 0.55) * low;
    let blood = creep * (0.55 + 0.45 * beat);

    let hit = max(wound(p, in.border_widths.z, in.border_widths.w), wound(p, in.border_radius.x, in.border_radius.y));
    let red = clamp(max(blood * 0.85, hit * 0.80), 0.0, 1.0);

    let a = 1.0 - (1.0 - night) * (1.0 - red);
    let rgb = vec3(0.088, 0.002, 0.002) * red * (1.0 + hit) / max(a, 0.001) + vec3(0.002, 0.002, 0.004) * tint.w;
    return vec4(rgb, a * solid);
}
