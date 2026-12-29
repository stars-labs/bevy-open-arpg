// What every surface of the world shares: the mood of a place, the light of the
// night sky, mist, the scanned surfaces, and the opening in front of the hero.

#import bevy_pbr::{
    mesh_view_bindings::{view, globals},
    pbr_functions,
    pbr_types,
}
#ifdef SCREEN_SPACE_AMBIENT_OCCLUSION
#import bevy_pbr::mesh_view_bindings::screen_space_ambient_occlusion_texture
#endif

struct Mood {
    // Light from above, from the side and from below; sky.w = strength of the reflection.
    sky: vec4<f32>,
    horizon: vec4<f32>,
    bounce: vec4<f32>,
    // Direction to the moon; w = brightness of its reflection.
    moon: vec4<f32>,
    // Ground mist: colour and thickness.
    mist: vec4<f32>,
    // Distance: colour and thickness.
    haze: vec4<f32>,
    // Mist: height of its floor, how fast it thins out upwards, drift in x and z.
    air: vec4<f32>,
    // Metres from the camera to the hero, radius of the opening, wetness, height the hero stands on.
    focus: vec4<f32>,
    // Colour of dust or moss on ledges; w = how much of it.
    ledge: vec4<f32>,
}

struct Scan {
    colour: vec3<f32>,
    bump: vec2<f32>,
    height: f32,
}

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i), hash21(i + vec2(1.0, 0.0)), u.x),
        mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), u.x),
        u.y,
    );
}

fn cloud(p: vec2<f32>) -> f32 {
    return noise(p) * 0.55 + noise(p * 2.13 + 7.1) * 0.30 + noise(p * 4.41 + 3.7) * 0.15;
}

fn scan(
    colours: texture_2d_array<f32>,
    shapes: texture_2d_array<f32>,
    filtering: sampler,
    uv: vec2<f32>,
    layer: i32,
    dx: vec2<f32>,
    dy: vec2<f32>,
) -> Scan {
    let shape = textureSampleGrad(shapes, filtering, uv, layer, dx, dy).xyz;
    var out: Scan;
    out.colour = textureSampleGrad(colours, filtering, uv, layer, dx, dy).rgb;
    out.bump = shape.xy * 2.0 - 1.0;
    out.height = shape.z;
    return out;
}

// What a ray into the night meets, softened by roughness.
fn night(mood: Mood, d: vec3<f32>, rough: f32) -> vec3<f32> {
    let up = d.y * 0.5 + 0.5;
    var c = mix(mood.bounce.rgb, mood.horizon.rgb, smoothstep(0.22, 0.56, up));
    c = mix(c, mood.sky.rgb, smoothstep(0.52, 1.0, up));
    let near_moon = max(dot(d, mood.moon.xyz), 0.0);
    return c + mood.sky.rgb * mood.moon.w * pow(near_moon, mix(70.0, 3.0, rough)) * mix(1.0, 0.10, rough);
}

fn screen_occlusion(frag: vec2<f32>) -> f32 {
#ifdef SCREEN_SPACE_AMBIENT_OCCLUSION
    return textureLoad(screen_space_ambient_occlusion_texture, vec2<i32>(frag), 0i).r;
#else
    return 1.0;
#endif
}

// Light of the sky on a surface, diffuse and mirrored. Ready for the screen: exposure does not apply.
fn sky_light(mood: Mood, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, metal: f32, rough: f32, open: f32) -> vec3<f32> {
    let f0 = mix(vec3(0.03), albedo, metal);
    let ndv = max(dot(n, v), 1e-3);
    let r = rough * vec4(-1.0, -0.0275, -0.572, 0.022) + vec4(1.0, 0.0425, 1.04, -0.04);
    let a = min(r.x * r.x, exp2(-9.28 * ndv)) * r.x + r.y;
    let ab = vec2(-1.04, 1.04) * a + r.zw;
    let mirrored = night(mood, reflect(-v, n), rough) * (f0 * ab.x + ab.y) * mood.sky.w;
    let hidden = clamp(pow(ndv + open, exp2(-16.0 * rough * rough - 1.0)) - 1.0 + open, 0.0, 1.0);
    return night(mood, n, 1.0) * albedo * (1.0 - metal) * open + mirrored * hidden;
}

// Mist on the ground and haze behind the hero.
fn air(mood: Mood, colour: vec3<f32>, p: vec3<f32>) -> vec3<f32> {
    let eye = view.world_position.xyz;
    let far = distance(p, eye);
    let fall = max(eye.y - p.y, 0.5);
    let drift = mood.air.zw * globals.time;
    let wisps = noise(p.xz * 0.12 + drift) * 0.62 + noise(p.xz * 0.37 - drift * 1.6) * 0.38;
    let depth = mood.mist.w * mood.air.y * exp(-max(p.y - mood.air.x, -1.5) / mood.air.y) * far / fall;
    // The air around the hero is clear.
    let hero = eye - view.world_from_view[2].xyz * mood.focus.x;
    let clear = smoothstep(2.5, 15.0, distance(p.xz, hero.xz));
    let veil = 1.0 - exp(-depth * smoothstep(0.22, 0.86, wisps) * mix(0.12, 1.0, clear));
    let behind = max(far - mood.focus.x - 2.0, 0.0);
    let haze = 1.0 - exp(-behind * behind * mood.haze.w);
    var c = mix(mix(colour, mood.mist.rgb, veil), mood.haze.rgb, haze);
    // A sea of fog fills the gorges; its billows lie in two layers.
    if p.y < mood.focus.w - 2.5 {
        let ray = (p - eye) / far;
        for (var i = 0; i < 2; i += 1) {
            let level = mood.focus.w - 7.5 + f32(i) * 2.6;
            let q = eye + ray * ((level - eye.y) / min(ray.y, -0.05));
            let slow = globals.time * vec2(0.016, 0.009) * (1.0 + f32(i) * 0.7);
            let bulk = cloud(q.xz * 0.085 + slow + f32(i) * 13.0) * 0.7 + cloud(q.xz * 0.27 - slow * 1.7) * 0.3;
            let under = smoothstep(level + 1.2, level - 1.8, p.y);
            let light = mix(mood.mist.rgb * 0.55, mood.sky.rgb * 1.5, smoothstep(0.30, 0.72, bulk));
            c = mix(c, light, under * smoothstep(0.18, 0.62, bulk + 0.12 * f32(1 - i)) * mix(0.95, 0.6, f32(i)));
        }
    }
    return c;
}

// A wall between the camera and the hero opens around them, down to knee height.
fn opened(mood: Mood, p: vec3<f32>, frag: vec2<f32>) -> bool {
    let forward = -view.world_from_view[2].xyz;
    let ray = p - view.world_position.xyz;
    let along = dot(ray, forward);
    if along > mood.focus.x - 1.6 {
        return false;
    }
    let chest = view.world_position.xyz + forward * mood.focus.x;
    let height = p.y - (chest.y - 1.0);
    if height < 0.45 {
        return false;
    }
    let reach = mood.focus.y * along / mood.focus.x;
    let side = length(ray - forward * along);
    let keep = max(smoothstep(reach * 0.72, reach, side), smoothstep(0.75, 0.45, height));
    let grain = fract(52.9829189 * fract(dot(floor(frag), vec2(0.06711056, 0.00583715))));
    return keep < 0.02 || keep < grain;
}

struct Surface {
    albedo: vec3<f32>,
    metal: f32,
    rough: f32,
    // Shading normal and normal of the form.
    normal: vec3<f32>,
    form: vec3<f32>,
    // Share of the sky that is seen from here.
    open: f32,
    glow: vec3<f32>,
}

#ifndef PREPASS_PIPELINE
fn lit(mood: Mood, s: Surface, frag: vec4<f32>, world: vec4<f32>, flags: u32) -> vec4<f32> {
    var input = pbr_types::pbr_input_new();
    input.flags = flags;
    input.is_orthographic = view.clip_from_view[3].w == 1.0;
    input.V = pbr_functions::calculate_view(world, input.is_orthographic);
    input.frag_coord = frag;
    input.world_position = world;
    input.world_normal = s.form;
    input.N = s.normal;
    let open = s.open * screen_occlusion(frag.xy);
    // Crevices stay darker in direct light too.
    let albedo = s.albedo * mix(1.0, open, 0.45);
    input.material.base_color = vec4(albedo, 1.0);
    input.material.metallic = s.metal;
    input.material.perceptual_roughness = clamp(s.rough, 0.05, 1.0);
    input.material.reflectance = vec3(0.36);
    input.material.emissive = vec4(sky_light(mood, s.normal, input.V, s.albedo, s.metal, s.rough, open) + s.glow, 0.0);
    var colour = pbr_functions::apply_pbr_lighting(input);
    colour = vec4(air(mood, colour.rgb, world.xyz), 1.0);
    return pbr_functions::main_pass_post_lighting_processing(input, colour);
}
#endif
