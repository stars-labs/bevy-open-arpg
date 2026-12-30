// Bodies, relics and other things that bring their own pictures: colour; shape with
// glow; openness, roughness and metal. What has happened to a body travels in the tag
// of its mesh: flash, ash, frost and fire, eight bits each.

#import bevy_pbr::mesh_functions::get_tag
#import "shaders/world.wgsl"::{Mood, cloud, left, noise}

#ifdef PREPASS_PIPELINE
#import bevy_pbr::prepass_io::{FragmentOutput, VertexOutput}
#else
#import "shaders/world.wgsl"::{Surface, calm, lit, over, staged}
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
    // Bodies stay in the middle of the scale whatever their pictures say: black steel is
    // lifted, and white hair in the light of a fire is not a lamp.
    let full = colour * look.tint.rgb;
    let strength = max(dot(full, vec3(0.21, 0.72, 0.07)), 1e-4);
    s.albedo = min(full * 0.42 * (1.0 - exp(-4.2 * strength)) / strength, vec3(0.55));
    s.metal = stuff.z;
    s.rough = calm(normal, clamp(stuff.y, 0.22, 1.0));
    s.open = stuff.x;
    s.normal = normal;
    s.form = form;
    s.glow = look.glow.rgb * shape.z * (0.75 + 0.25 * sin(globals.time * 3.1 + p.x * 4.0));

    let v = normalize(view.world_position.xyz - p);
    // Edges follow the form, not its scratches.
    let soft = normalize(form * 1.6 + normal);
    let turned = 1.0 - max(dot(soft, v), 0.0);

    // Frost settles on what faces the sky and grows out of the edges; under it the body stays itself.
    if mark.z > 0.0 {
        let grain = cloud(p.xz * 6.0 + p.y * 3.0) * 0.6 + noise(p.xy * 31.0 + p.z * 17.0) * 0.4;
        let cover = smoothstep(0.42, 0.72, grain * 0.7 + soft.y * 0.28 + turned * 0.30 + mark.z * 0.55 - 0.45);
        let own = dot(s.albedo, vec3(0.3, 0.5, 0.2));
        s.albedo = mix(s.albedo * mix(vec3(1.0), vec3(0.62, 0.86, 1.06), mark.z), vec3(0.34, 0.45, 0.54) + own * 0.5, cover * 0.72);
        s.metal *= 1.0 - 0.8 * cover;
        s.rough = mix(s.rough, 0.34, cover);
        s.glow += vec3(0.05, 0.17, 0.30) * mark.z * turned * turned;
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

    s.glow += staged(mood, s, v, look.tint.w, 0.0);
    // A blow flashes along the edges of the body; its form and colour stay.
    s.glow += vec3(1.7, 1.30, 0.95) * mark.x * (0.02 + 0.08 * max(dot(normal, over()), 0.0) + 0.80 * turned * turned);

    var out: FragmentOutput;
    out.color = lit(mood, s, in.position, in.world_position, mesh[in.instance_index].flags);
    return out;
}
#endif
