// Masonry, timber and iron of the kit. A vertex names its surface and shifts the
// scan by its own seed, so no two stones look alike; a negative seed asks for the
// texture position it brings along (grain of wood, weave of cloth).

#import bevy_pbr::{
    mesh_bindings::mesh,
    mesh_functions::{get_tag, get_world_from_local},
}
#import "shaders/world.wgsl"::{CARRIED, Mood, WHOLE, clear_of, cut, left}

#ifdef PREPASS_PIPELINE
#import bevy_pbr::prepass_io::{FragmentOutput, VertexOutput}
#else
#import "shaders/world.wgsl"::{Surface, calm, cloud, lit, scan, slate, staged}
#import bevy_pbr::{forward_io::{FragmentOutput, VertexOutput}, mesh_view_bindings::{globals, view}}
#endif

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> mood: Mood;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var colours: texture_2d_array<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var shapes: texture_2d_array<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var filtering: sampler;

const PLANKS: i32 = 3;
const BARK: i32 = 4;
const SLATES: i32 = 5;
const CLOTH: i32 = 10;
const MARBLE: i32 = 13;
const STRAW: i32 = 14;
// The surface that is never seen: roofs above the picture are nothing but their shadow.
const SHADE: i32 = 17;

// Blades and cloth have a face of their own on either side: their backs are not there.
fn is_back(outside: bool, kind: i32) -> bool {
    return !outside && (kind == CLOTH || kind == STRAW);
}

// What somebody carries has their marks in its tag and falls to ashes with them. Pieces of the
// world end at the height in theirs; the small things that are drawn together have none.
fn is_gone(instance: u32, kind: i32, p: vec3<f32>, pixel: vec2<f32>) -> bool {
    if kind == SHADE {
        return true;
    }
    let tag = get_tag(instance);
    if tag >= CARRIED {
        return left(p, unpack4x8unorm(tag).y) < 0.0;
    }
    if tag == 0u {
        return (kind == STRAW || kind == BARK) && clear_of(mood, p, pixel);
    }
    return p.y > get_world_from_local(instance)[3].y + cut(tag);
}

// The surface that closes a piece where it is cut (`LID` in `tools/blender/kit/shapes.py`).
fn is_lid(look: f32) -> bool {
    return fract(look + 0.5) > 0.6;
}

#ifdef PREPASS_PIPELINE
#ifdef PREPASS_FRAGMENT
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) outside: bool) -> FragmentOutput {
    var out: FragmentOutput;
#ifdef NORMAL_PREPASS
    // Only the camera asks for normals: shadows of an opened wall stay whole.
    let kind = i32(in.uv_b.x + 0.5);
    if is_back(outside, kind) || is_gone(in.instance_index, kind, in.world_position.xyz, in.position.xy) {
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

// The scan of metal at its mean.
const OLD_IRON: vec3<f32> = vec3(0.063, 0.057, 0.054);

// What the eye sees where a piece is cut through: broken stone with some dust on it, or wood.
fn section(kind: i32, at: vec3<f32>) -> Surface {
    let wood = kind == PLANKS || kind == BARK;
    let fine = distance(view.world_position.xyz, at) * 0.0007;
    let grain = scan(colours, shapes, filtering, at.xz * 0.7, select(8, 11, wood), vec2(fine, 0.0), vec2(0.0, fine));
    let stone = mix(slate(grain.colour, 0.62) * 0.9, mood.ledge.rgb * (0.6 + 0.6 * grain.height), 0.30);
    var s: Surface;
    s.albedo = select(stone, grain.colour * 0.9, wood);
    s.metal = 0.0;
    s.rough = 0.95;
    s.form = vec3(0.0, 1.0, 0.0);
    s.normal = normalize(vec3(grain.bump.x, 1.0, -grain.bump.y));
    s.open = 0.7 + 0.3 * grain.height;
    s.glow = vec3(0.0);
    return s;
}

// From one pixel to the next. Browsers want these asked for before the ways part.
struct Steps {
    dx: vec3<f32>,
    dy: vec3<f32>,
    gx: vec2<f32>,
    gy: vec2<f32>,
    // How sharply the form turns: high along edges.
    bend: f32,
}

fn stone(in: VertexOutput, kind: i32, steps: Steps, carried: bool, outside: bool) -> Surface {
    let p = in.world_position.xyz;
    let form = normalize(in.world_normal) * select(-1.0, 1.0, outside);
    let seed = in.uv_b.y;
    let hue = HUE[kind];
    var look = KIND[kind];
    let armour = carried && look.w > 0.5;
    look.y *= select(1.0, 2.4, armour || carried && kind == COALS);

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
        let gx = steps.gx * look.y;
        let gy = steps.gy * look.y;
        let s = scan(colours, shapes, filtering, uv, i32(look.x), gx, gy);
        colour = s.colour;
        height = s.height;
        let a = cross(steps.dy, form);
        let b = cross(form, steps.dx);
        let t = a * gx.x + b * gy.x;
        let u = a * gx.y + b * gy.y;
        let fit = inverseSqrt(max(max(dot(t, t), dot(u, u)), 1e-12));
        normal = normalize(form + (t * s.bump.x - u * s.bump.y) * fit * hue.w);
    } else {
        let q = (local + vec3(17.3, 9.1, 23.7) * seed) * look.y;
        let lx = (back * steps.dx) * look.y;
        let ly = (back * steps.dy) * look.y;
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
        let edge = smoothstep(7.0, 24.0, steps.bend);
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
        // Clouds drift through it. Where one looks straight into a face it is hottest; faces
        // that turn away show its colour, so that a crystal keeps its edges.
        let drift = cloud(local.xy * 9.0 + vec2(globals.time * 0.35, seed * 9.0));
        let hot = in.color.rgb * 1.6;
        let into = pow(saturate(dot(form, normalize(view.world_position.xyz - p))), 1.6);
        glow = (hot * mix(1.8, 6.8, drift) + hot * hot * 1.4 * drift) * mix(0.14, 1.15, into);
        colour = hot * 0.1;
    } else if kind == WAX {
        glow = vec3(0.32, 0.12, 0.03) * smoothstep(0.02, 0.30, local.y);
    } else if armour {
        // The scan is an old painted wall. What somebody wears or strikes with is looked after:
        // forged metal of one colour, dull and dark in its corners, rubbed bright along its edges.
        colour = mix(OLD_IRON * in.color.rgb * 1.6 * hue.rgb, colour, 0.16);
        let blows = cloud(local.xz * 21.0 + local.y * vec2(17.0, 13.0) + seed);
        let corner = smoothstep(0.92, 0.45, open);
        let rubbed = smoothstep(60.0, 220.0, steps.bend) * (1.0 - corner);
        colour *= mix(0.78, 1.12, blows) * mix(1.0, 0.42, corner) * mix(1.0, 1.45, rubbed);
        rough = clamp(look.z + (0.5 - blows) * 0.22 + corner * 0.30 - rubbed * 0.12, 0.16, 0.95);
        metal *= 1.0 - corner * 0.5;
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
    s.rough = clamp(rough, 0.06, 1.0);
    s.normal = normal;
    s.form = form;
    s.open = open * (0.7 + 0.3 * height);
    s.glow = glow;
    return s;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) outside: bool) -> FragmentOutput {
    let p = in.world_position.xyz;
    let steps = Steps(
        dpdx(p), dpdy(p), dpdx(in.uv), dpdy(in.uv),
        length(fwidth(in.world_normal)) / max(length(fwidth(p)), 1e-4),
    );
    let kind = i32(in.uv_b.x + 0.5);
    let tag = get_tag(in.instance_index);
    if is_back(outside, kind) || is_gone(in.instance_index, kind, p, in.position.xy) {
        discard;
    }
    // Where a piece is cut a surface of its mesh closes it. A ray that meets the inside of a
    // stone beside that came in through the cut as well. The shadow of what was taken away
    // does not lie on it.
    let lid = is_lid(in.uv_b.x);
    let bare = lid || (!outside && tag != 0u && tag < WHOLE);
    var at = p;
    if bare && !lid {
        let way = view.world_position.xyz - p;
        let high = get_world_from_local(in.instance_index)[3].y + cut(tag);
        at = p + way * clamp((high - p.y) / max(way.y, 0.1), 0.0, 0.9);
    }
    var s: Surface;
    if bare {
        s = section(kind, at);
    } else {
        s = stone(in, kind, steps, tag >= CARRIED, outside);
    }
    s.rough = calm(s.normal, s.rough);
    if tag >= CARRIED {
        s.glow += staged(mood, s, normalize(view.world_position.xyz - p), 1.0, 1.0);
        let ash = unpack4x8unorm(tag).y;
        s.albedo *= mix(1.0, 0.12, smoothstep(0.0, 0.35, ash));
        s.glow += vec3(6.0, 1.3, 0.12) * smoothstep(0.10, 0.0, left(p, ash)) * step(0.004, ash);
    }
    var out: FragmentOutput;
    let flags = select(mesh[in.instance_index].flags, 0u, bare);
    out.color = lit(mood, s, in.position, vec4(at, 1.0), flags);
    return out;
}
#endif
