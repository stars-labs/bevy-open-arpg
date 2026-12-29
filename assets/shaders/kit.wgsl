// Masonry, timber and iron of the kit. A vertex names its surface and shifts the
// scan by its own seed, so no two stones look alike; a negative seed asks for the
// texture position it brings along (grain of wood, weave of cloth).

#import bevy_pbr::{
    mesh_bindings::mesh,
    mesh_functions::get_world_from_local,
}
#import "shaders/world.wgsl"::{Mood, opened}

#ifdef PREPASS_PIPELINE
#import bevy_pbr::prepass_io::{FragmentOutput, VertexOutput}
#else
#import "shaders/world.wgsl"::{Scan, Surface, cloud, lit, noise, scan, slate}
#import bevy_pbr::{forward_io::{FragmentOutput, VertexOutput}, mesh_view_bindings::globals}
#endif

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> mood: Mood;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var colours: texture_2d_array<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var shapes: texture_2d_array<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var filtering: sampler;

// The surface that is never seen.
const SHADE: f32 = 17.0;

#ifdef PREPASS_PIPELINE
#ifdef PREPASS_FRAGMENT
@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var out: FragmentOutput;
#ifdef NORMAL_PREPASS
    // Only the camera asks for normals: shadows of an opened wall stay whole, and a roof
    // above the picture is nothing but its shadow.
    if in.uv_b.x > SHADE - 0.5 || opened(mood, in.world_position.xyz, in.position.xy) {
        discard;
    }
    out.normal = vec4(normalize(in.world_normal) * 0.5 + 0.5, 1.0);
#endif
#ifdef UNCLIPPED_DEPTH_ORTHO_EMULATION
    out.frag_depth = in.unclipped_depth;
#endif
    return out;
}
#endif
#else

const BRONZE: i32 = 7;
const COALS: i32 = 8;
const WAX: i32 = 9;
const CLOTH: i32 = 10;
const STEEL: i32 = 15;
const GLOW: i32 = 16;

// Layer in the arrays, tiles per metre, roughness, metal.
var<private> KIND: array<vec4<f32>, 17> = array(
    vec4(9.0, 0.42, 0.78, 0.0),   // ashlar
    vec4(10.0, 0.45, 0.80, 0.0),  // masonry
    vec4(8.0, 0.30, 0.84, 0.0),   // cliff
    vec4(11.0, 0.55, 0.74, 0.0),  // planks
    vec4(14.0, 0.70, 0.90, 0.0),  // bark
    vec4(12.0, 0.45, 0.62, 0.0),  // slates
    vec4(13.0, 0.80, 0.48, 0.90), // iron
    vec4(13.0, 0.90, 0.36, 1.0),  // bronze
    vec4(8.0, 1.60, 0.95, 0.0),   // coals
    vec4(9.0, 0.30, 0.42, 0.0),   // wax
    vec4(14.0, 1.90, 0.95, 0.0),  // cloth
    vec4(9.0, 0.90, 0.60, 0.0),   // bone
    vec4(13.0, 0.90, 0.26, 1.0),  // gold
    vec4(9.0, 0.25, 0.34, 0.0),   // marble
    vec4(15.0, 0.50, 0.95, 0.0),  // straw
    vec4(13.0, 1.60, 0.28, 1.0),  // steel
    vec4(9.0, 2.00, 0.40, 0.0),   // whatever glows of itself
);

// Colour over the scan; w = strength of the relief.
var<private> HUE: array<vec4<f32>, 17> = array(
    vec4(0.96, 0.98, 1.04, 0.9),
    vec4(1.0, 1.0, 1.0, 1.1),
    vec4(1.0, 1.0, 1.0, 1.2),
    vec4(1.0, 1.0, 1.0, 1.0),
    vec4(1.0, 1.0, 1.0, 1.3),
    vec4(1.0, 1.0, 1.0, 1.0),
    vec4(2.6, 2.5, 2.5, 0.6),
    vec4(8.2, 5.4, 3.0, 0.5),
    vec4(0.14, 0.13, 0.125, 1.0),
    vec4(3.9, 3.4, 2.5, 0.15),
    vec4(3.2, 3.2, 3.2, 0.5),
    vec4(3.1, 2.8, 2.3, 0.5),
    vec4(15.0, 10.0, 3.6, 0.3),
    vec4(2.6, 2.6, 2.7, 0.2),
    vec4(2.5, 2.15, 1.5, 0.2),
    vec4(8.0, 8.2, 8.8, 0.25),
    vec4(1.0, 1.0, 1.0, 0.1),
);

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let p = in.world_position.xyz;
    let dx = dpdx(p);
    let dy = dpdy(p);
    let bend = length(fwidth(in.world_normal)) / max(length(fwidth(p)), 1e-4);
    if in.uv_b.x > SHADE - 0.5 || opened(mood, p, in.position.xy) {
        discard;
    }
    let form = normalize(in.world_normal);
    let kind = clamp(i32(in.uv_b.x + 0.5), 0, 16);
    let seed = in.uv_b.y;
    let look = KIND[kind];
    let hue = HUE[kind];

    // The piece's own axes in metres, whatever its turn and size.
    let m = get_world_from_local(in.instance_index);
    let size = length(m[0].xyz);
    let turn = mat3x3(m[0].xyz / size, m[1].xyz / size, m[2].xyz / size);
    let back = transpose(turn);
    let local = back * (p - m[3].xyz);
    let own = back * form;

    var colour = vec3(0.0);
    var height = 0.0;
    var normal = form;
    if seed < 0.0 {
        let uv = in.uv * look.y;
        let gx = dpdx(in.uv) * look.y;
        let gy = dpdy(in.uv) * look.y;
        let s = scan(colours, shapes, filtering, uv, i32(look.x), gx, gy);
        colour = s.colour;
        height = s.height;
        let a = cross(dy, form);
        let b = cross(form, dx);
        let t = a * gx.x + b * gy.x;
        let u = a * gx.y + b * gy.y;
        let fit = inverseSqrt(max(max(dot(t, t), dot(u, u)), 1e-12));
        normal = normalize(form + (t * s.bump.x - u * s.bump.y) * fit * hue.w);
    } else {
        let q = (local + vec3(17.3, 9.1, 23.7) * seed) * look.y;
        let lx = (back * dx) * look.y;
        let ly = (back * dy) * look.y;
        var w = abs(own);
        w = w * w * w * w;
        w /= w.x + w.y + w.z;
        var push = vec3(0.0);
        var sum = 0.0;
        if w.x > 0.06 {
            let s = scan(colours, shapes, filtering, vec2(q.z, -q.y), i32(look.x), vec2(lx.z, -lx.y), vec2(ly.z, -ly.y));
            colour += s.colour * w.x;
            height += s.height * w.x;
            push += vec3(0.0, s.bump.y, s.bump.x) * w.x;
            sum += w.x;
        }
        if w.y > 0.06 {
            let s = scan(colours, shapes, filtering, q.xz, i32(look.x), lx.xz, ly.xz);
            colour += s.colour * w.y;
            height += s.height * w.y;
            push += vec3(s.bump.x, 0.0, -s.bump.y) * w.y;
            sum += w.y;
        }
        if w.z > 0.06 {
            let s = scan(colours, shapes, filtering, vec2(q.x, -q.y), i32(look.x), vec2(lx.x, -lx.y), vec2(ly.x, -ly.y));
            colour += s.colour * w.z;
            height += s.height * w.z;
            push += vec3(s.bump.x, s.bump.y, 0.0) * w.z;
            sum += w.z;
        }
        colour /= sum;
        height /= sum;
        normal = normalize(turn * (own + push / sum * hue.w));
    }

    colour *= in.color.rgb * 1.6 * hue.rgb;
    var rough = look.z + (0.5 - height) * 0.16;
    var metal = look.w;
    var open = in.color.a;
    var glow = vec3(0.0);

    let mineral = kind <= 2 || kind == 5 || kind == 13;
    if mineral {
        colour = slate(colour, 0.62) * 0.92;

        // Edges: rubbed pale where they catch the sky, dirty in the joints.
        let edge = smoothstep(7.0, 24.0, bend);
        colour *= mix(1.0, mix(0.55, 1.55, smoothstep(-0.05, 0.45, form.y)), edge);
        rough = mix(rough, rough * 0.8, edge);

        // Weather runs down the faces.
        let stain = cloud(vec2(local.x + local.z, local.y * 0.22) * 1.7 + seed * 0.3);
        colour *= mix(0.72, 1.12, stain);

        // Dust and moss settle on ledges, damp earth climbs up the foot.
        let grain = cloud(p.xz * 1.3 + 4.0);
        let ledge = smoothstep(0.62, 0.92, normal.y) * mood.ledge.w * smoothstep(0.30, 0.62, grain + height * 0.25);
        colour = mix(colour, mood.ledge.rgb * (0.75 + 0.5 * height), ledge * 0.8);
        rough = mix(rough, 0.95, ledge);
        let foot = smoothstep(0.85, 0.0, local.y * size - grain * 0.45);
        colour *= mix(vec3(1.0), vec3(0.52, 0.53, 0.54), foot);
        rough = mix(rough, 0.62, foot * mood.focus.z);
    } else if kind == COALS {
        let beat = cloud(local.xz * 3.0 + vec2(globals.time * 0.21, seed * 9.0));
        // The hollows glow, the crust is dead.
        let heat = in.color.r * 1.6 * smoothstep(0.25, 0.8, beat) * smoothstep(0.75, 0.15, height);
        glow = vec3(7.5, 1.35, 0.12) * heat * heat;
    } else if kind == GLOW {
        // Clouds drift through it; the rim is deeper in colour than the core.
        let drift = cloud(local.xy * 9.0 + vec2(globals.time * 0.35, seed * 9.0));
        let hot = in.color.rgb * 1.6;
        glow = hot * mix(1.6, 6.5, drift * abs(form.y * 0.4 + 0.6)) + hot * hot * 1.2 * drift;
        colour = hot * 0.1;
    } else if kind == WAX {
        glow = vec3(0.32, 0.12, 0.03) * smoothstep(0.02, 0.30, local.y);
    } else if metal > 0.5 {
        // Rust and soot eat the metal where the scan is low.
        let worn = smoothstep(0.55, 0.30, height + (cloud(local.xz * 5.0 + local.y * 4.0) - 0.5) * 0.7);
        let eaten = worn * select(1.0, 0.30, kind == STEEL);
        metal = mix(metal, 0.15, eaten * 0.8);
        rough = mix(rough, 0.85, eaten);
        colour = mix(colour, colour * vec3(0.42, 0.33, 0.27), eaten);
        if kind == BRONZE {
            // Bronze whose tint is greener than red has stood in the rain: verdigris lies on
            // its shoulders and has run down its sides.
            let old = saturate((in.color.g / max(in.color.r, 0.01) - 1.0) * 2.2);
            let runs = cloud(vec2(atan2(local.x, local.z) * 7.0, local.y * 0.7) + seed);
            let crust = old * smoothstep(0.34, 0.62, runs * 0.75 + max(own.y, 0.0) * 0.30 + (cloud(local.xz * 3.1 + local.y * 2.3) - 0.5) * 0.5);
            colour = mix(colour * mix(1.0, 0.42, old), vec3(0.085, 0.190, 0.165) * (0.45 + 1.1 * height), crust);
            metal *= 1.0 - crust * 0.92;
            rough = mix(rough, 0.86, crust);
        }
    }

    var s: Surface;
    s.albedo = min(colour, vec3(0.95));
    s.metal = metal;
    s.rough = rough;
    s.normal = normal;
    s.form = form;
    s.open = open * (0.7 + 0.3 * height);
    s.glow = glow;
    var out: FragmentOutput;
    out.color = lit(mood, s, in.position, in.world_position, mesh[in.instance_index].flags);
    return out;
}
#endif
