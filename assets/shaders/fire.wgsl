// A fire: one tongue of flame that always faces the camera and sparks that rise
// from it. All movement comes from the clock and the place, nothing from the game.

#import bevy_pbr::{
    mesh_functions::{get_tag, get_world_from_local},
    mesh_view_bindings::{globals, view},
    view_transformations::position_world_to_clip,
}
#import "shaders/world.wgsl"::{cut, noise}

struct Look {
    // Hot core and cool edge; w = height and width of the flame in metres.
    core: vec4<f32>,
    edge: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> look: Look;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    // Corner of the square, 0..1.
    @location(2) uv: vec2<f32>,
    // Number of the spark, 0 for the flame.
    @location(3) spark: vec2<f32>,
}

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) spark: f32,
    @location(2) @interpolate(flat) phase: f32,
    @location(3) life: f32,
}

@vertex
fn vertex(in: Vertex) -> Out {
    let m = get_world_from_local(in.instance_index);
    let foot = m[3].xyz;
    let size = length(m[1].xyz);
    let phase = fract(sin(dot(foot.xz, vec2(12.9898, 78.233))) * 43758.5453) * 40.0;
    let right = view.world_from_view[0].xyz;
    let up = normalize(mix(vec3(0.0, 1.0, 0.0), view.world_from_view[1].xyz, 0.55));
    let t = globals.time;
    let tall = look.core.w * size;
    let wide = look.edge.w * size;
    var out: Out;
    out.uv = in.uv;
    out.spark = in.spark.x;
    out.phase = phase;
    out.life = 0.0;
    var p = foot;
    if in.spark.x < 0.5 {
        p += right * (in.uv.x - 0.5) * wide * 1.8 + up * (in.uv.y * 1.12 - 0.08) * tall;
    } else {
        let r = in.spark.y;
        let life = fract(t * (0.28 + 0.34 * r) + r * 17.0 + phase);
        let turn = r * 91.0 + phase;
        let drift = vec3(cos(turn), 0.0, sin(turn)) * wide * (0.18 + 0.55 * life)
            + vec3(sin(t * 1.7 + turn), 0.0, cos(t * 1.3 + turn * 1.3)) * 0.12 * life * tall;
        let at = foot + drift + vec3(0.0, tall * (0.25 + life * (1.6 + 1.4 * r)), 0.0);
        let grain = (0.010 + 0.014 * r) * (1.0 - life * 0.6) * (0.6 + tall * 0.5);
        p = at + right * (in.uv.x - 0.5) * 2.0 * grain + view.world_from_view[1].xyz * (in.uv.y - 0.5) * 2.0 * grain;
        out.life = life;
    }
    // It is out of sight with what it burns on.
    let tag = get_tag(in.instance_index);
    let shown = tag == 0u || cut(tag) > 0.0;
    out.position = select(vec4(0.0, 0.0, -1.0, 1.0), position_world_to_clip(p), shown);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let t = globals.time;
    if in.spark > 0.5 {
        let d = length(in.uv - 0.5) * 2.0;
        let glow = smoothstep(1.0, 0.0, d) * smoothstep(0.0, 0.12, in.life) * smoothstep(1.0, 0.45, in.life);
        return vec4(mix(look.core.rgb, look.edge.rgb, in.life) * glow * 3.0, 0.0);
    }
    // Air that rises and tears: three sizes of it, the small ones faster.
    let x = (in.uv.x - 0.5) * 2.0;
    let y = in.uv.y * 1.06 - 0.03;
    let broad = noise(vec2(x * 1.3 + in.phase, y * 1.5 - t * 1.5));
    let middle = noise(vec2(x * 3.3 - in.phase, y * 2.7 - t * 2.6));
    let fine = noise(vec2(x * 7.9 + in.phase * 2.0, y * 5.6 - t * 4.3));
    let tear = broad * 0.5 + middle * 0.32 + fine * 0.18;
    let bent = x + ((broad - 0.5) * 0.75 + (middle - 0.5) * 0.35) * y;
    // One great tongue and two that come and go beside it.
    let left = 0.42 + 0.30 * noise(vec2(t * 1.9, in.phase));
    let right = 0.42 + 0.30 * noise(vec2(t * 1.7 + 40.0, in.phase));
    let inside = max(
        tongue(bent, y, 0.0, 1.0, 0.44),
        max(tongue(bent, y, -0.44, left, 0.26), tongue(bent, y, 0.42, right, 0.27)),
    ) - (1.0 - tear) * (0.10 + 0.42 * y) + 0.10;
    let flame = smoothstep(0.0, 0.20, inside);
    let hot = smoothstep(0.10, 0.46, inside) * smoothstep(1.05, 0.25, y);
    let colour = mix(look.edge.rgb, look.core.rgb, hot);
    let edge = smoothstep(1.0, 0.86, abs(x)) * smoothstep(1.0, 0.86, y) * smoothstep(0.0, 0.06, y);
    return vec4(colour * flame * edge, 0.0);
}

// How deep a point lies in a tongue of flame.
fn tongue(x: f32, y: f32, middle: f32, height: f32, half_width: f32) -> f32 {
    let up = y / height;
    if up > 1.0 {
        return -1.0;
    }
    let width = half_width * pow(1.0 - up, 0.75) * mix(0.72, 1.0, smoothstep(0.0, 0.25, up));
    return width - abs(x - middle * (1.0 - up * 0.55));
}
