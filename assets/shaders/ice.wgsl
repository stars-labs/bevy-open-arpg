// Ice that broke out of the ground: deep in colour where it is clear, white where it is
// bruised, with light caught in its edges. One sees through it: every face is drawn twice,
// first those on the far side, then the near ones. `shard` in `tools/blender/kit/arms.py`
// writes what a point knows of its face.

#import bevy_pbr::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_functions::get_world_from_local,
    mesh_view_bindings::view,
}
#import "shaders/world.wgsl"::{Mood, Surface, cloud, lit, noise, over}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> mood: Mood;

const DEEP: vec3<f32> = vec3(0.020, 0.115, 0.215);
const SNOW: vec3<f32> = vec3(0.62, 0.78, 0.92);

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let p = in.world_position.xyz;
    let v = normalize(view.world_position.xyz - p);
    let n = normalize(in.world_normal);
    let m = get_world_from_local(in.instance_index);
    let size = length(m[0].xyz);
    let back = transpose(mat3x3(m[0].xyz, m[1].xyz, m[2].xyz)) * (1.0 / size);
    let own = back * (p - m[3].xyz) / size;

    // How high over the ground, and metres to the nearest edge of this face.
    let high = in.color.r * 1.6;
    let edge = min(min(in.uv.x, in.uv.y), in.color.g * 1.6) * 0.25 * size;
    let fine = fwidth(edge);
    let rough_edge = 0.65 + 0.7 * noise(own.xy * 23.0 + own.z * 17.0);
    let line = smoothstep(max(0.011 * rough_edge, fine * 1.6), 0.0, edge);
    let soft = exp(-edge * 34.0);

    // The ray bends and goes on inside, where it meets veils of air and the planes of cracks.
    let way = back * refract(-v, n, 0.76);
    var veil = 0.0;
    for (var i = 1; i < 4; i += 1) {
        let q = own + way * 0.030 * f32(i);
        veil += smoothstep(0.52, 0.86, cloud(vec2(q.x + q.z * 0.7, q.y * 0.40 - q.z * 0.2) * 11.0 + f32(i) * 7.3)) * (0.55 - 0.12 * f32(i));
    }
    let q = own + way * 0.045;
    let bent = noise(vec2(q.x * 1.2 - q.z, q.y * 0.55 + q.z * 0.4) * 15.0);
    let crack = smoothstep(0.045, 0.0, abs(bent - 0.5)) * smoothstep(0.35, 0.7, noise(q.yz * 6.0 + 3.0));
    let foot = smoothstep(0.34, 0.02, high + (noise(own.xz * 19.0 + own.y * 13.0) - 0.5) * 0.22);

    let facing = max(dot(n, v), 0.0);
    let slant = pow(1.0 - facing, 2.5);
    let white = saturate(foot * 0.85 + veil * 0.45 + line * 0.55 + crack * 0.35);

    var s: Surface;
    s.albedo = mix(DEEP, SNOW, white);
    s.metal = 0.0;
    s.rough = mix(0.09, 0.80, saturate(foot + veil * 0.4));
    s.form = n;
    s.normal = normalize(n + (vec3(noise(own.yz * 14.0), noise(own.zx * 14.0), noise(own.xy * 14.0)) - 0.5) * 0.10);
    s.open = 1.0;
    // Light wanders through it and comes out where it is thin.
    s.glow = DEEP * mix(0.7, 2.2, saturate(high)) * (0.6 + 0.8 * slant)
        + vec3(0.42, 0.78, 1.10) * (line * 0.75 + soft * 0.16 + crack * 0.30);
    // The light the figures stand in glances off some faces.
    let glance = pow(max(dot(reflect(-v, s.normal), over()), 0.0), 22.0);
    let shine = vec3(0.75, 0.92, 1.10) * glance * 0.9;

    let cover = saturate(0.36 + 0.45 * slant + 0.60 * white);
    // `lit` asks for derivatives: only after it may the ways part.
    let body = lit(mood, s, in.position, in.world_position, 0u).rgb;
    var out: FragmentOutput;
    if in.color.b > 0.3 {
        // The far side, seen through the shard: its edges, and the night that comes in there.
        let come = 0.35 + 0.65 * saturate(dot(-n, mood.moon.xyz) * 0.5 + 0.5);
        let light = vec3(0.10, 0.36, 0.62) * (line * 1.1 + soft * 0.35) * come + DEEP * 0.7 * come;
        out.color = vec4(light, 0.20 + 0.25 * line);
    } else {
        out.color = vec4(body * mix(cover, 1.0, 0.35) + shine, cover);
    }
    return out;
}
