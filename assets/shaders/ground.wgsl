// The ground: nine scanned surfaces laid over each other by their own height,
// rock where it is steep, puddles in the hollows.

#import bevy_pbr::{
    mesh_bindings::mesh,
    mesh_functions,
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    mesh_view_bindings::{globals, view},
    view_transformations::position_world_to_clip,
}
#import "shaders/world.wgsl"::{Mood, Scan, Surface, calm, cloud, hash21, lit, noise, scan, slate}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> mood: Mood;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var colours: texture_2d_array<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var shapes: texture_2d_array<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var filtering: sampler;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // ash, dirt, mud, moss
    @location(2) soft: vec4<f32>,
    // straw, flags, crazed paving, cobbles
    @location(3) hard: vec4<f32>,
    // rubble, water, soot, open sky
    @location(4) more: vec4<f32>,
}

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec4<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) soft: vec4<f32>,
    @location(3) hard: vec4<f32>,
    @location(4) more: vec4<f32>,
}

@vertex
fn vertex(in: Vertex) -> Out {
    var out: Out;
    let world_from_local = mesh_functions::get_world_from_local(in.instance_index);
    out.world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(in.position, 1.0));
    out.position = position_world_to_clip(out.world.xyz);
    out.normal = in.normal;
    out.soft = in.soft;
    out.hard = in.hard;
    out.more = in.more;
    return out;
}

const KINDS: i32 = 9;
const CLIFF: i32 = 8;

// Layer in the arrays, tiles per metre, roughness, strength of the relief.
var<private> KIND: array<vec4<f32>, 9> = array(
    vec4(0.0, 0.31, 0.92, 0.9),   // ash
    vec4(1.0, 0.36, 0.88, 1.0),   // dirt
    vec4(6.0, 0.40, 0.70, 1.0),   // mud
    vec4(7.0, 0.38, 0.90, 1.0),   // moss
    vec4(15.0, 0.42, 0.92, 1.0),  // straw
    vec4(2.0, 0.27, 0.44, 1.1),   // flags
    vec4(3.0, 0.30, 0.48, 1.1),   // crazed
    vec4(4.0, 0.36, 0.42, 1.2),   // cobbles
    vec4(5.0, 0.40, 0.85, 1.2),   // rubble
);

// Small waves that run with the wind; long stretches between them lie almost still.
fn waves(p: vec2<f32>, strength: f32) -> vec3<f32> {
    let t = globals.time;
    let e = vec2(0.12, 0.0);
    let on = mat2x2(0.55, 0.84, -0.84, 0.55) * 2.6;
    var q = mat2x2(0.86, 0.51, -0.51, 0.86) * p * vec2(0.8, 1.7);
    var run = vec2(0.10, 0.36);
    var share = 0.50;
    var slope = vec2(0.0);
    for (var i = 0; i < 4; i += 1) {
        let at = q + run * t;
        slope += share * vec2(noise(at + e.xy) - noise(at - e.xy), noise(at + e.yx) - noise(at - e.yx));
        q = on * q + 11.3;
        run *= 1.8;
        share *= 0.66;
    }
    let wind = 0.25 + 0.75 * smoothstep(0.35, 0.70, cloud(p * 0.045 + t * vec2(0.012, 0.020)));
    slope *= wind * strength;
    return normalize(vec3(-slope.x, 1.0, -slope.y));
}

// Under the water the drowned still carry their lamps; slowly they walk about.
fn drowned_lamps(p: vec2<f32>) -> vec3<f32> {
    let q = p / 11.0;
    var light = 0.0;
    for (var i = 0; i < 4; i += 1) {
        let cell = floor(q - 0.5) + vec2(f32(i % 2), f32(i / 2));
        let own = hash21(cell + 17.0);
        if own < 0.42 {
            continue;
        }
        let walk = globals.time * (0.05 + 0.06 * own) + own * 40.0;
        let at = cell + 0.5 + vec2(sin(walk), cos(walk * 0.77)) * 0.30;
        let far = distance(q, at) * 11.0 * (0.92 + 0.16 * noise(p * 2.6 + globals.time * 0.5));
        light += (exp(-far * far * 1.1) + 0.16 * exp(-far * far * 0.10)) * (0.55 + 0.45 * sin(walk * 3.1));
    }
    return vec3(0.055, 0.34, 0.31) * light;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let p = in.world.xyz;
    let dx = dpdx(p);
    let dy = dpdy(p);
    let form = normalize(in.normal);
    // How sharply the ground turns, per metre.
    let bend = length(dpdx(form)) / max(length(dx), 1e-4);

    var weight: array<f32, 9>;
    weight[0] = in.soft.x;
    weight[1] = in.soft.y;
    weight[2] = in.soft.z;
    weight[3] = in.soft.w;
    weight[4] = in.hard.x;
    weight[5] = in.hard.y;
    weight[6] = in.hard.z;
    weight[7] = in.hard.w;
    weight[8] = in.more.x;

    // Large patches of slightly different tone, and small ones that break the edges.
    let broad = cloud(p.xz * 0.055);
    let fine = cloud(p.xz * 0.85 + 11.0);

    var top = 0.0;
    var scans: array<Scan, 9>;
    var rise: array<f32, 9>;
    for (var i = 0; i < KINDS; i += 1) {
        rise[i] = -1.0;
        let w = weight[i];
        if w < 0.02 {
            continue;
        }
        let kind = KIND[i];
        let paved = i >= 5 && i <= 7;
        var uv = p.xz * kind.y;
        var gx = dx.xz * kind.y;
        var gy = dy.xz * kind.y;
        var s = scan(colours, shapes, filtering, uv, i32(kind.x), gx, gy);
        if !paved {
            // Loose ground: a second, turned copy hides the repetition.
            let turn = mat2x2(0.62, 0.785, -0.785, 0.62);
            let other = scan(colours, shapes, filtering, turn * uv * 0.83 + 0.37, i32(kind.x), turn * gx * 0.83, turn * gy * 0.83);
            let share = smoothstep(0.40, 0.60, noise(p.xz * 0.23 + f32(i) * 5.3) + (other.height - s.height) * 0.3);
            s.colour = mix(s.colour, other.colour, share);
            s.bump = mix(s.bump, transpose(turn) * other.bump, share);
            s.height = mix(s.height, other.height, share);
        }
        scans[i] = s;
        let torn = (fine - 0.5) * 0.5 + (cloud(p.xz * 0.31 + f32(i) * 7.7) - 0.5) * 0.7;
        let edge = w + torn * smoothstep(0.0, 0.3, w) * smoothstep(1.0, 0.7, w);
        rise[i] = edge * 1.25 + s.height * 0.55;
        top = max(top, rise[i]);
    }

    var colour = vec3(0.0);
    var bump = vec2(0.0);
    var height = 0.0;
    var rough = 0.0;
    var sum = 1e-4;
    for (var i = 0; i < KINDS; i += 1) {
        let share = max(rise[i] - top + 0.16, 0.0);
        if share <= 0.0 || rise[i] < 0.0 {
            continue;
        }
        colour += scans[i].colour * share;
        bump += scans[i].bump * KIND[i].w * share;
        height += scans[i].height * share;
        rough += KIND[i].z * share;
        sum += share;
    }
    colour /= sum;
    bump /= sum;
    height /= sum;
    rough /= sum;
    var normal = normalize(vec3(form.x + bump.x * form.y, form.y, form.z - bump.y * form.y));

    // Rock on steep ground, seen from the side it faces.
    let steep = smoothstep(0.80, 0.66, form.y + (fine - 0.5) * 0.10);
    if steep > 0.0 {
        let across = abs(form.x) > abs(form.z);
        let uv = select(p.xy, p.zy, across) * vec2(0.24, -0.24);
        let gx = select(dx.xy, dx.zy, across) * vec2(0.24, -0.24);
        let gy = select(dy.xy, dy.zy, across) * vec2(0.24, -0.24);
        let s = scan(colours, shapes, filtering, uv, CLIFF, gx, gy);
        colour = mix(colour, s.colour, steep);
        rough = mix(rough, 0.82, steep);
        height = mix(height, s.height, steep);
        let side = select(vec3(s.bump, 0.0), vec3(0.0, s.bump.y, s.bump.x), across);
        normal = normalize(mix(normal, form + side * 1.3, steep));
    }

    let green = in.soft.w + in.hard.x;
    colour = slate(colour, 0.62 - 0.40 * clamp(green, 0.0, 1.0));
    colour *= mix(0.80, 1.18, broad) * mix(0.92, 1.06, fine);
    // The night has wetted some stretches more than others.
    rough = mix(rough + 0.14, rough - 0.06, smoothstep(0.35, 0.65, broad));

    // Soot of the great fire.
    colour *= mix(1.0, 0.36, in.more.z * smoothstep(0.15, 0.75, in.more.z + (fine - 0.5) * 0.5));

    // Damp everywhere, water in the hollows. Between cobbles it stands in the joints, and
    // their crowns look out of it.
    let water = in.more.y * mood.focus.z;
    let hollow = min(water * 1.2, 0.85) - 0.10 + (broad - 0.5) * 0.9 + (fine - 0.5) * 0.25;
    let level = min(hollow, mix(9.0, 0.44 + (fine - 0.5) * 0.35, in.hard.w));
    let puddle = smoothstep(0.0, 0.14, level - height * 0.72) * smoothstep(0.93, 0.985, form.y) * smoothstep(0.05, 0.25, water);
    let damp = clamp(water * 1.2 + puddle, 0.0, 1.0);
    colour *= mix(1.0, 0.48, damp) * mix(1.0, 0.55, puddle);
    rough = mix(mix(rough, rough * 0.72, damp), 0.12, smoothstep(0.42, 0.55, puddle));
    // The edge where the ground breaks off does not shine.
    rough = mix(rough, 1.0, smoothstep(0.7, 1.6, bend));

    var glow = vec3(0.0);
    var dim = 0.0;
    if puddle > 0.0 {
        // Still water mirrors the night: it is black, and the clouds round the moon lie in it.
        // The moon itself only glints there; along the shore it would draw a white line.
        normal = normalize(mix(normal, waves(p.xz * 1.6, 0.12), smoothstep(0.0, 0.40, puddle)));
        let up = reflect(normalize(p - view.world_position), normal);
        let clouds = smoothstep(0.36, 0.70, cloud(p.xz * 0.30 + up.xz * 3.0 + globals.time * vec2(0.010, 0.006)));
        let moonlit = 0.14 + 0.90 * pow(max(dot(up, mood.moon.xyz), 0.0), 10.0);
        glow = mood.sky.rgb * moonlit * mix(0.15, 1.0, clouds) * smoothstep(0.25, 0.80, puddle) * in.more.w;
        dim = 0.88 * smoothstep(0.0, 0.20, puddle);
    }
    // Open water far below the way is black and deep, and the wind goes over it. Water with
    // soot in it is as black, but lies still.
    let deep = smoothstep(2.2, 3.0, mood.focus.w - p.y);
    let still = smoothstep(0.35, 0.65, in.more.z);
    let lake = max(deep, still) * smoothstep(0.90, 0.98, in.more.y) * smoothstep(0.93, 0.985, form.y);
    if lake > 0.0 {
        colour = mix(colour, vec3(0.004, 0.011, 0.013), lake);
        glow = mix(glow, drowned_lamps(p.xz), lake);
        // The moon breaks into flecks on the waves.
        rough = mix(rough, mix(0.13, 0.22, deep), lake);
        normal = normalize(mix(normal, waves(p.xz, mix(0.30, 2.0, deep)), lake));
        dim = mix(dim, 0.86, lake);
    }

    var s: Surface;
    s.albedo = colour;
    s.metal = 0.0;
    s.rough = calm(normal, clamp(rough, 0.06, 1.0));
    s.normal = normal;
    s.form = form;
    s.open = in.more.w * mix(0.62 + 0.38 * height, 1.0, puddle);
    s.glow = glow;
    s.dim = dim;
    return lit(mood, s, in.position, in.world, MESH_FLAGS_SHADOW_RECEIVER_BIT);
}
