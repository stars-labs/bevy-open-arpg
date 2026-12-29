// Bodies, relics and other things that bring their own pictures: colour; shape with
// glow; openness, roughness and metal. What has happened to a body travels in the tag
// of its mesh: flash, ash, frost and fire, eight bits each.

#import bevy_pbr::mesh_functions::get_tag
#import "shaders/world.wgsl"::{Mood, cloud, noise}

#ifdef PREPASS_PIPELINE
#import bevy_pbr::prepass_io::{FragmentOutput, VertexOutput}
#else
#import "shaders/world.wgsl"::{Surface, lit}
#import bevy_pbr::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_bindings::mesh,
    mesh_view_bindings::{globals, view},
}
#endif

struct Look {
    tint: vec4<f32>,
    glow: vec4<f32>,
    ember: vec4<f32>,
}

struct Paint {
    mood: Mood,
    look: Look,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> paint: Paint;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var colour_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var shape_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var stuff_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(4) var filtering: sampler;

fn marks(instance: u32) -> vec4<f32> {
    return unpack4x8unorm(get_tag(instance));
}

// Below zero where the body has fallen to ashes already.
fn left(p: vec3<f32>, ash: f32) -> f32 {
    let grain = cloud(p.xz * 6.0 + p.y * 2.3) * 0.6 + cloud(p.xy * 9.0 + p.z * 4.0) * 0.4;
    return grain - (ash * 1.2 - 0.1);
}

#ifdef PREPASS_PIPELINE
#ifdef PREPASS_FRAGMENT
@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var out: FragmentOutput;
    let ash = marks(in.instance_index).y;
    if ash > 0.0 && left(in.world_position.xyz, ash) < 0.0 {
        discard;
    }
#ifdef NORMAL_PREPASS
    out.normal = vec4(normalize(in.world_normal) * 0.5 + 0.5, 1.0);
#endif
#ifdef UNCLIPPED_DEPTH_ORTHO_EMULATION
    out.frag_depth = in.unclipped_depth;
#endif
    return out;
}
#endif
#else

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) outside: bool) -> FragmentOutput {
    let p = in.world_position.xyz;
    let mark = marks(in.instance_index);
    let look = paint.look;
    let mood = paint.mood;
    let colour = textureSample(colour_map, filtering, in.uv).rgb;
    let shape = textureSample(shape_map, filtering, in.uv).xyz;
    let stuff = textureSample(stuff_map, filtering, in.uv).xyz;
    let dx = dpdx(p);
    let dy = dpdy(p);
    let gx = dpdx(in.uv);
    let gy = dpdy(in.uv);
    var burnt = 1.0;
    if mark.y > 0.0 {
        burnt = left(p, mark.y);
        if burnt < 0.0 {
            discard;
        }
    }

    // The relief lies along the picture's axes on the surface.
    let form = normalize(in.world_normal) * select(-1.0, 1.0, outside);
    let a = cross(dy, form);
    let b = cross(form, dx);
    let t = a * gx.x + b * gy.x;
    let u = a * gx.y + b * gy.y;
    let fit = inverseSqrt(max(max(dot(t, t), dot(u, u)), 1e-16));
    let bump = shape.xy * 2.0 - 1.0;
    let up = sqrt(max(1.0 - dot(bump, bump), 0.04));
    let normal = normalize((t * bump.x - u * bump.y) * fit + form * up);

    var s: Surface;
    s.albedo = colour * look.tint.rgb;
    s.metal = stuff.z;
    s.rough = clamp(stuff.y, 0.22, 1.0);
    s.open = stuff.x;
    s.normal = normal;
    s.form = form;
    s.glow = look.glow.rgb * shape.z * (0.75 + 0.25 * sin(globals.time * 3.1 + p.x * 4.0));

    let v = normalize(view.world_position.xyz - p);
    let turned = 1.0 - max(dot(normal, v), 0.0);

    // Frost creeps up from the feet and out of the hollows.
    if mark.z > 0.0 {
        let cover = smoothstep(0.35, 0.65, cloud(p.xz * 5.0 + p.y * 3.0) + mark.z - 0.5);
        s.albedo = mix(s.albedo, vec3(0.55, 0.72, 0.86), cover * 0.75);
        s.metal *= 1.0 - cover;
        s.rough = mix(s.rough, 0.28, cover);
        s.glow += vec3(0.04, 0.12, 0.22) * cover * (0.4 + turned);
    }
    if mark.w > 0.0 {
        let lick = cloud(vec2(p.x + p.z, p.y * 0.7) * 5.0 - vec2(0.0, globals.time * 2.6));
        // The flames stand around the body; on it only the edges and the folds smoulder.
        let heat = smoothstep(0.62, 1.0, lick * 0.75 + turned * 0.45);
        s.albedo *= 1.0 - 0.35 * mark.w;
        s.glow += vec3(1.5, 0.30, 0.025) * heat * mark.w;
    }
    if mark.y > 0.0 {
        s.albedo *= mix(1.0, 0.12, smoothstep(0.0, 0.35, mark.y));
        s.glow += look.ember.rgb * (smoothstep(0.10, 0.0, burnt) * 4.0 + smoothstep(0.30, 0.0, burnt) * 0.5);
    }

    // Figures stand in a light of their own that falls over the viewer's left shoulder:
    // it lifts them off the ground wherever they are.
    let over = normalize(view.world_from_view[1].xyz * 0.80 + view.world_from_view[2].xyz * 0.52
        - view.world_from_view[0].xyz * 0.42);
    let stage = mood.moonlight.rgb * 0.40 + vec3(0.150, 0.132, 0.112);
    s.glow += s.albedo * (1.0 - 0.5 * s.metal) * mix(0.35, 1.0, stuff.x) * max(dot(normal, over), 0.0) * stage;

    // The night outlines every figure on the side of the moon.
    let edge = 1.6 * pow(turned, 2.6) * smoothstep(-0.35, 0.75, dot(normal, mood.moon.xyz)) * stuff.x;
    s.glow += mood.sky.rgb * edge * look.tint.w;
    s.glow = mix(s.glow, vec3(1.7, 1.35, 1.05) * (0.35 + 0.65 * turned), mark.x);

    var out: FragmentOutput;
    out.color = lit(mood, s, in.position, in.world_position, mesh[in.instance_index].flags);
    return out;
}
#endif
