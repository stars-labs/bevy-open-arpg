// A fire: three flames that face the camera, two low ones before a high one, and sparks that
// rise from them. All movement comes from the clock and the place, nothing from the game.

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
    // Number of the flame or, after those, of the spark; and a number between 0 and 1.
    @location(3) part: vec2<f32>,
}

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) part: f32,
    @location(2) @interpolate(flat) phase: f32,
    @location(3) life: f32,
}

// Where the flames stand on their bed: to the right and towards the viewer, in widths of the
// fire; half their own width in the same measure, and their height as a share of the whole.
var<private> FLAMES: array<vec4<f32>, 3> = array(
    vec4(0.00, -0.08, 0.59, 1.00),
    vec4(-0.24, 0.12, 0.36, 0.62),
    vec4(0.23, 0.16, 0.40, 0.52),
);

// A flame has air on both sides of it, for its tongues.
const AIR: f32 = 1.35;

@vertex
fn vertex(in: Vertex) -> Out {
    let m = get_world_from_local(in.instance_index);
    let foot = m[3].xyz;
    let size = length(m[1].xyz);
    let phase = fract(sin(dot(foot.xz, vec2(12.9898, 78.233))) * 43758.5453) * 40.0;
    let right = view.world_from_view[0].xyz;
    let near = normalize(vec3(view.world_from_view[2].x, 0.0, view.world_from_view[2].z));
    let up = normalize(mix(vec3(0.0, 1.0, 0.0), view.world_from_view[1].xyz, 0.55));
    let t = globals.time;
    let tall = look.core.w * size;
    let wide = look.edge.w * size;
    var out: Out;
    out.uv = in.uv;
    out.part = in.part.x;
    out.phase = phase;
    out.life = 0.0;
    var p = foot;
    if in.part.x < 2.5 {
        let flame = FLAMES[i32(in.part.x)];
        p += (right * (flame.x + (in.uv.x - 0.5) * 2.0 * AIR * flame.z) + near * flame.y) * wide
            + up * (in.uv.y * 1.12 - 0.08) * tall * flame.w;
    } else {
        let r = in.part.y;
        let life = fract(t * (0.28 + 0.34 * r) + r * 17.0 + phase);
        let turn = r * 91.0 + phase;
        let drift = vec3(cos(turn), 0.0, sin(turn)) * wide * (0.18 + 0.55 * life)
            + vec3(sin(t * 1.7 + turn), 0.0, cos(t * 1.3 + turn * 1.3)) * 0.12 * life * tall;
        let at = foot + drift + vec3(0.0, tall * (0.25 + life * (1.6 + 1.4 * r)), 0.0);
        let grain = (0.010 + 0.014 * r) * (1.0 - life * 0.6) * (0.6 + tall * 0.5);
        p = at + right * (in.uv.x - 0.5) * 2.0 * grain + view.world_from_view[1].xyz * (in.uv.y - 0.5) * 2.0 * grain;
        out.life = life;
    }
    // It is out of sight as soon as its bed is, or as it hides somebody (`src/world/cover.rs`).
    let tag = get_tag(in.instance_index);
    let shown = tag == 0u || cut(tag) > 0.005;
    out.position = select(vec4(0.0, 0.0, -1.0, 1.0), position_world_to_clip(p), shown);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    if in.part > 2.5 {
        let d = length(in.uv - 0.5) * 2.0;
        let glow = smoothstep(1.0, 0.0, d) * smoothstep(0.0, 0.12, in.life) * smoothstep(1.0, 0.45, in.life);
        return vec4(mix(look.core.rgb, look.edge.rgb, in.life) * glow * 3.0, 0.0);
    }
    // Low flames are quicker.
    let t = globals.time * select(1.25, 1.0, in.part < 0.5);
    let own = in.phase + in.part * 7.7;
    let x = (in.uv.x - 0.5) * 2.0 * AIR;
    let y = in.uv.y * 1.12 - 0.08;
    let up = max(y, 0.0);
    // What rises sways and leans to the middle, and the air tears it: three sizes of it, the
    // small ones faster.
    let sway = noise(vec2(x * 0.8 + own, y - t * 1.1)) - 0.5;
    let bent = (x + sway * up) * (1.0 + 0.75 * up);
    let broad = noise(vec2(bent * 2.1 + own, y * 0.75 - t * 1.4));
    let middle = noise(vec2(bent * 4.7 - own + broad * 0.8, y * 1.5 - t * 2.5));
    let fine = noise(vec2(bent * 10.3 + own * 2.0 + middle * 0.7, y * 3.7 - t * 4.2));
    let tear = broad * 0.46 + middle * 0.34 + fine * 0.20;
    let deep = min(0.75 - 0.94 * bent * bent, 0.62) + (tear - 0.5) * 2.1 + 0.06 - y * 1.02;
    let heat = saturate(deep * 1.05) * (1.0 - 0.30 * y) * (0.62 + 0.46 * middle + 0.30 * fine);
    let rim = look.edge.rgb * mix(0.30, 1.05, smoothstep(0.03, 0.36, heat));
    let colour = mix(rim, look.core.rgb * 0.9, smoothstep(0.34, 0.95, heat));
    let foot = smoothstep(0.0, 0.16, y - 0.10 * x * x);
    let border = smoothstep(AIR, AIR - 0.25, abs(x)) * smoothstep(1.04, 0.94, y);
    return vec4(colour * smoothstep(0.0, 0.16, deep) * foot * border * 0.62, 0.0);
}
