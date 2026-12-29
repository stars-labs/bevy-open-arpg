// A bar that fills, with pointed ends like the bronze around it.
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
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.547);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let solid = in.border_widths.x;
    let level = in.border_widths.y;
    let ghost = in.border_widths.z;
    let barrier = in.border_widths.w;
    let flash = in.border_radius.x;
    let point = in.border_radius.y; // length of the pointed ends, in heights
    let steps = in.border_radius.z; // so many parts, 0 for one
    let back = in.border_radius.w; // how solid the empty part is

    let wide = in.size.x / in.size.y;
    let y = in.uv.y * 2.0 - 1.0;
    let x = in.uv.x * wide;
    let near = min(x, wide - x);
    let edge = near - abs(y) * point;
    let shape = clamp(edge * in.size.y + 0.5, 0.0, 1.0);
    let t = globals.time;

    let smoke = noise(vec2(x * 1.6 - t * 0.5, in.uv.y * 2.2)) * 0.6 + noise(vec2(x * 4.0 - t * 0.9, in.uv.y * 4.0 + 5.0)) * 0.4;
    // A round body: light on its upper third, dark below.
    let body = 1.0 - pow(abs(y + 0.25), 2.2) * 0.62;
    var full = mix(humour.deep.rgb, humour.body.rgb, clamp(body * (0.55 + 0.75 * smoke), 0.0, 1.0));
    full += humour.light.rgb * exp(-pow((y + 0.52) * 4.2, 2.0)) * 0.30;
    let head = (level - in.uv.x) * wide;
    full += humour.light.rgb * exp(-max(head, 0.0) * 3.4) * 0.55;
    full += humour.light.rgb * flash * 0.8;

    let width = fwidth(in.uv.x);
    let on = clamp((level - in.uv.x) / width + 0.5, 0.0, 1.0) * step(0.0005, level);
    let was = clamp((ghost - in.uv.x) / width + 0.5, 0.0, 1.0) * (1.0 - on);
    var rgb = vec3(0.004, 0.004, 0.006);
    var a = back;
    rgb = mix(rgb, vec3(0.62, 0.52, 0.42) * (0.6 + 0.4 * body), was * 0.85);
    a = mix(a, 1.0, was * 0.9);
    rgb = mix(rgb, full, on);
    a = mix(a, 1.0, on);
    if barrier > 0.001 {
        let shield = clamp((barrier - in.uv.x) / width + 0.5, 0.0, 1.0);
        let line = exp(-pow((y + 0.70) * 5.0, 2.0)) + 0.18;
        rgb = mix(rgb, vec3(1.0, 0.84, 0.52), shield * clamp(line, 0.0, 1.0) * 0.8);
        a = max(a, shield * line);
    }
    if steps > 1.5 {
        let part = fract(in.uv.x * steps);
        let gap = min(part, 1.0 - part) / steps * in.size.x;
        let inner = step(0.5 / steps, in.uv.x) * step(in.uv.x, 1.0 - 0.5 / steps);
        rgb *= mix(1.0, smoothstep(0.3, 1.6, gap) * 0.75 + 0.25, inner);
    }
    return vec4(rgb, a * shape * solid);
}
