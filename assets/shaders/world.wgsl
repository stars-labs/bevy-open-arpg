// What every surface of the world shares: the mood of a place, the light of moon,
// sky and fires, mist, the scanned surfaces, and the opening in front of the hero.

#import bevy_pbr::mesh_view_bindings::{view, globals}
#ifndef PREPASS_PIPELINE
#import bevy_pbr::{
    clustered_forward as clusters,
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    mesh_view_bindings::clustered_lights,
    mesh_view_types::{POINT_LIGHT_FLAGS_CONTACT_SHADOWS_ENABLED_BIT, POINT_LIGHT_FLAGS_SHADOWS_ENABLED_BIT},
    pbr_functions,
    shadows,
}
#endif
#ifdef SCREEN_SPACE_AMBIENT_OCCLUSION
#import bevy_pbr::mesh_view_bindings::screen_space_ambient_occlusion_texture
#endif

struct Mood {
    // Light from above, from the side and from below; sky.w = strength of the reflection,
    // horizon.w = how much of a lamp's light the air throws back, bounce.w = share of the
    // moonlight on what faces the viewer.
    sky: vec4<f32>,
    horizon: vec4<f32>,
    // w = share of the moonlight that lies on what faces the viewer.
    bounce: vec4<f32>,
    // Direction to the moon; w = brightness of its reflection.
    moon: vec4<f32>,
    // What a white wall facing the moon looks like; w = how much passing clouds take away.
    moonlight: vec4<f32>,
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
    // How much of the depths below the way the sea of fog hides.
    depths: vec4<f32>,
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

// All stone and soil of this country is of one cold grey; the scans bring warmer ones.
fn slate(colour: vec3<f32>, share: f32) -> vec3<f32> {
    let grey = dot(colour, vec3(0.30, 0.55, 0.15));
    return mix(colour, grey * vec3(0.90, 1.0, 1.12), share);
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
    let behind = max(far - mood.focus.x - 4.0, 0.0);
    // Nothing is seen of the rim of the land.
    let rim = smoothstep(25.0, 33.0, distance(p.xz, hero.xz));
    let haze = max(1.0 - exp(-behind * behind * mood.haze.w), rim);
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
            c = mix(c, light, under * smoothstep(0.18, 0.62, bulk + 0.12 * f32(1 - i)) * mix(0.95, 0.6, f32(i)) * mood.depths.x);
        }
    }
    return c;
}

// What stands between the camera and the hero is breached, block by block: down to the
// height of a man's chest before them, less and less towards the camera and to the sides,
// so that nothing is left hanging in the air.
const BLOCK: vec3<f32> = vec3(0.62, 0.36, 0.62);

// How far a block has gone: up to 0 it stands, from 1 on nothing is left of it.
fn breach(mood: Mood, cell: vec3<f32>) -> f32 {
    let forward = -view.world_from_view[2].xyz;
    let hero = view.world_position + forward * mood.focus.x;
    let level = length(forward.xz);
    let ahead = forward.xz / level;
    let middle = (cell + 0.5) * BLOCK;
    let way = hero.xz - middle.xz;
    let near = dot(way, ahead);
    let side = abs(dot(way, vec2(-ahead.y, ahead.x)));
    let sight = (near - 1.6) * -forward.y / level;
    let stays = max(1.25, sight) + max(side - mood.focus.y, 0.0) * 1.5;
    let height = middle.y - (hero.y - 1.0) + hash21(cell.xz + cell.y * 17.0) * 0.5;
    // A block shrinks as the hero comes near, it does not blink. What stands right before
    // the eye is not drawn at all.
    let close = 5.5 - distance(middle, view.world_position.xyz);
    return max(min((height - stays) * 3.0, (near - 0.1) * 2.0), close);
}

fn opened(mood: Mood, p: vec3<f32>) -> bool {
    let cell = floor(p / BLOCK);
    let q = abs(p / BLOCK - cell - 0.5) * 2.0;
    return max(q.x, max(q.y, q.z)) > 1.0 - breach(mood, cell);
}

struct Break {
    at: vec3<f32>,
    normal: vec3<f32>,
}

// A ray that meets the inside of a wall has passed through the break before: where, and
// which way the break faces.
fn broken(mood: Mood, p: vec3<f32>) -> Break {
    let way = normalize(view.world_position.xyz - p + vec3(1e-4));
    let side = sign(way);
    var cell = floor(p / BLOCK);
    var out = Break(p, vec3(0.0, 1.0, 0.0));
    for (var i = 0; i < 8; i += 1) {
        let reach = ((cell + max(side, vec3(0.0))) * BLOCK - p) / way;
        let first = min(reach.x, min(reach.y, reach.z));
        let axis = step(reach, vec3(first));
        cell += axis * side;
        if breach(mood, cell) > 0.5 {
            out = Break(p + way * first, normalize(axis * side));
            break;
        }
    }
    return out;
}

// Below zero where a body and what it carries have fallen to ashes already.
fn left(p: vec3<f32>, ash: f32) -> f32 {
    let grain = cloud(p.xz * 6.0 + p.y * 2.3) * 0.6 + cloud(p.xy * 9.0 + p.z * 4.0) * 0.4;
    return grain - (ash * 1.2 - 0.1);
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
const PI: f32 = 3.14159265;

// Shapes finer than a pixel do not glitter: they make the surface rougher (after
// Tokuyoshi and Kaplanyan, 2019).
fn calm(normal: vec3<f32>, rough: f32) -> f32 {
    let dx = dpdx(normal);
    let dy = dpdy(normal);
    let spread = min(0.318 * (dot(dx, dx) + dot(dy, dy)), 0.18);
    return sqrt(sqrt(min(pow(rough, 4.0) + spread, 1.0)));
}

// How much light comes back towards the eye, dull and glossy together.
fn thrown_back(s: Surface, f0: vec3<f32>, v: vec3<f32>, l: vec3<f32>, rough: f32) -> vec3<f32> {
    let h = normalize(v + l);
    let ndl = max(dot(s.normal, l), 0.0);
    let ndv = max(dot(s.normal, v), 1e-3);
    let ndh = max(dot(s.normal, h), 0.0);
    let a = rough * rough;
    let q = ndh * ndh * (a * a - 1.0) + 1.0;
    let k = a * 0.5;
    let seen = 0.25 / ((ndl * (1.0 - k) + k) * (ndv * (1.0 - k) + k));
    return (f0 + (1.0 - f0) * pow(1.0 - saturate(dot(v, h)), 5.0)) * a * a / (PI * q * q) * seen;
}

// Clouds drift past the moon: pools of light between large soft shadows.
fn cloud_gap(mood: Mood, p: vec3<f32>) -> f32 {
    let foot = p.xz - mood.moon.xz / mood.moon.y * p.y;
    let bulk = cloud(foot * 0.052 + globals.time * vec2(0.010, 0.006));
    return mix(1.0, smoothstep(0.36, 0.62, bulk), mood.moonlight.w);
}

// Where the light of the figures comes from: over the viewer's left shoulder.
fn over() -> vec3<f32> {
    return normalize(view.world_from_view[1].xyz * 0.80 + view.world_from_view[2].xyz * 0.52
        - view.world_from_view[0].xyz * 0.42);
}

// Figures and what they carry stand in a light of their own, and the night outlines them on
// the side of the moon: that lifts them off the ground wherever they are.
fn staged(mood: Mood, s: Surface, v: vec3<f32>, rim: f32) -> vec3<f32> {
    let stage = mood.moonlight.rgb * 0.78 + vec3(0.46, 0.41, 0.35);
    let soft = normalize(s.form * 1.6 + s.normal);
    let turned = 1.0 - max(dot(soft, v), 0.0);
    let edge = 1.6 * pow(turned, 2.4) * smoothstep(-0.35, 0.75, dot(soft, mood.moon.xyz)) * s.open;
    // Black steel and dark cloth still show their form.
    let front = (s.albedo * (1.0 - 0.5 * s.metal) + 0.022) * mix(0.35, 1.0, s.open) * max(dot(s.normal, over()), 0.0);
    return front * stage + (mood.sky.rgb + mood.moonlight.rgb * 0.05) * edge * rim;
}

fn lit(mood: Mood, s: Surface, frag: vec4<f32>, world: vec4<f32>, flags: u32) -> vec4<f32> {
    let p = world.xyz;
    let eye = view.world_position.xyz;
    let far = distance(eye, p);
    let v = (eye - p) / far;
    let rough = clamp(s.rough, 0.06, 1.0);
    let f0 = mix(vec3(0.03), s.albedo, s.metal);
    let open = s.open * screen_occlusion(frag.xy);
    // Crevices stay darker in direct light too.
    let dull = s.albedo * (1.0 - s.metal) * mix(1.0, open, 0.45);
    let depth = dot(vec4(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z), world);
    let shaded = (flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u;

    var c = sky_light(mood, s.normal, v, s.albedo, s.metal, rough, open) + s.glow;
    // The moon stands behind the scene; what faces the viewer is never black for all that.
    let back = view.world_from_view[2].xyz;
    let towards = saturate(dot(s.normal, normalize(vec3(back.x, 0.0, back.z))) - 0.10);
    c += dull * mood.moonlight.rgb * mood.bounce.w * towards * open;

    let moon = mood.moon.xyz;
    let facing = dot(s.normal, moon);
    // Where a flat facet already turns away from the moon and the round form it stands for
    // does not, the facet would shade itself in hard patches: there the shadow is asked for
    // from a little above it.
    let facet = normalize(cross(dpdy(p), dpdx(p)));
    let turned = saturate((dot(s.form, moon) - dot(facet, moon) * sign(dot(facet, s.form))) * 5.0);
    let above = vec4(p + s.form * 0.06 * turned, 1.0);
    if facing > 0.0 {
        var through = cloud_gap(mood, p);
        if shaded && through > 0.0 {
            // The mist around a shadow is lit and shines into it.
            through *= mix(0.15, 1.0, shadows::fetch_directional_shadow(0u, above, s.form, depth, frag.xy));
#ifdef CONTACT_SHADOWS
#ifdef DEPTH_PREPASS
            through *= pbr_functions::calculate_contact_shadow(above.xyz, frag.xy, moon, 12u);
#endif
#endif
        }
        let shine = PI * facing * through * thrown_back(s, f0, v, moon, rough) * mood.moonlight.rgb;
        c += mood.moonlight.rgb * facing * through * dull + shine / (1.0 + shine.b * 2.2);
    }

    // Fires, lamps and spells. Their light also hangs in the air in front of the surface.
    let ranges = clusters::unpack_clusterable_object_index_ranges(
        clusters::view_fragment_cluster_index(frag.xy, depth, false));
    // Water on worn stone is never flat: a flame in it falls apart into flecks.
    let w = p.xz;
    let ripple = vec2(noise(w * 5.0), noise(w * 5.0 + 37.0)) + vec2(noise(w * 17.0 + 11.0), noise(w * 17.0 + 53.0)) - 1.0;
    let lying = smoothstep(0.75, 0.95, s.form.y) * 0.24;
    let mirror = reflect(-v, normalize(s.normal + vec3(ripple.x, 0.0, ripple.y) * lying));
    var hanging = vec3(0.0);
    for (var i = ranges.first_point_light_index_offset; i < ranges.first_spot_light_index_offset; i += 1u) {
        let id = clusters::get_clusterable_object_id(i);
        let lamp = &clustered_lights.data[id];
        let to = (*lamp).position_radius.xyz - p;
        let size = (*lamp).position_radius.w;
        let d2 = dot(to, to);
        let edge = d2 * (*lamp).color_inverse_square_range.w;
        let window = pow(saturate(1.0 - edge * edge), 2.0);
        let light = (*lamp).color_inverse_square_range.rgb * window * view.exposure;

        // From the eye to the surface the ray passes the lamp at this distance. A lamp
        // without size is only there to see by: the air and wet stones do not show it.
        if size > 0.0 {
            let along = dot(to, v);
            let miss = sqrt(max(d2 - along * along, 0.0) + 0.12);
            let near = 1.0 / (1.0 + miss * miss * 0.35);
            hanging += light * (atan((far - along) / miss) + atan(along / miss)) / miss * near;
        }

        let l = to / sqrt(d2);
        let front = saturate((dot(s.normal, l) + 0.08) / 1.08);
        if front <= 0.0 {
            continue;
        }
        var through = 1.0;
        if shaded {
            if ((*lamp).flags & POINT_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
                through = shadows::fetch_point_shadow(id, world, s.form, frag.xy);
            }
#ifdef CONTACT_SHADOWS
#ifdef DEPTH_PREPASS
            if through > 0.0 && ((*lamp).flags & POINT_LIGHT_FLAGS_CONTACT_SHADOWS_ENABLED_BIT) != 0u {
                through *= pbr_functions::calculate_contact_shadow(p, frag.xy, l, 12u);
            }
#endif
#endif
        }
        var gloss = vec3(0.0);
        if size > 0.0 {
            // A flame is no point: its highlight is as large as itself, and it flickers.
            // The light hangs a little above it, so that it reaches far.
            let flame = to - vec3(0.0, 0.42, 0.0);
            let aside = dot(flame, mirror) * mirror - flame;
            let bright = normalize(flame + aside * saturate(size / max(length(aside), 1e-4)));
            let blur = max(rough, 0.20);
            let sharp = blur * blur / saturate(blur * blur + size / (3.0 * sqrt(d2)));
            gloss = thrown_back(s, f0, v, bright, blur) * sharp * sharp * 0.4;
        }
        // Close to a large fire it is not brighter than one step away.
        let come = light / (d2 + 0.25 + size * 2.5) * front * through;
        // A puddle shows a flame, but never as bright as the flame.
        let shine = come * gloss;
        c += come * dull / PI + shine / (1.0 + max(shine.r, max(shine.g, shine.b)) * 1.6);
    }
    c = air(mood, c, p) + hanging * mood.horizon.w;
    return vec4(c, 1.0);
}
#endif
