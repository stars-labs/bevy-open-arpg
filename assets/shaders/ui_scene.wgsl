// A painting that lives: near and far move against each other, fires breathe, fog drifts
// between the stones, sparks rise.
#import bevy_render::globals::Globals
#import bevy_ui::ui_vertex_output::UiVertexOutput

@group(0) @binding(1) var<uniform> globals: Globals;
/// Width over height of the painting; how far to the right that lies which must stay in the
/// picture; how many sparks; how much fog.
@group(1) @binding(0) var<uniform> about: vec4<f32>;
@group(1) @binding(1) var painting: texture_2d<f32>;
@group(1) @binding(2) var painting_sampler: sampler;
/// Red: how near; green: where fire is; blue: where fog may drift.
@group(1) @binding(3) var depth: texture_2d<f32>;
@group(1) @binding(4) var depth_sampler: sampler;

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2(0.1031, 0.1137));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

fn cloud(p: vec2<f32>) -> f32 {
    return noise(p) * 0.5 + noise(p * 2.1 + 3.7) * 0.3 + noise(p * 4.3 + 9.2) * 0.2;
}

/// Sparks of one size that rise and swing; p in heights of the picture.
fn sparks(p: vec2<f32>, size: f32, speed: f32, seed: f32) -> f32 {
    let t = globals.time;
    let q = vec2(p.x + sin(p.y * 5.0 + t * 0.5 + seed) * 0.02, p.y + t * speed) / size;
    let cell = floor(q);
    let luck = hash(cell + seed);
    let at = vec2(hash(cell + seed + 1.3), hash(cell + seed + 7.1)) * 0.7 + 0.15;
    let away = fract(q) - at;
    let twinkle = 0.35 + 0.65 * pow(0.5 + 0.5 * sin(t * (1.5 + luck * 4.0) + luck * 60.0), 2.0);
    return step(0.90, luck) * exp(-dot(away, away) * 1100.0 * size * 10.0) * twinkle;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let solid = in.border_widths.x;
    let sway = in.border_widths.yz;
    let zoom = in.border_widths.w;
    let glow = in.border_radius.x;
    let veil = in.border_radius.y; // dark at the left, for words
    let night = in.border_radius.z; // dark over everything

    // The painting covers the node.
    let aspect = in.size.x / in.size.y;
    var span = vec2(1.0);
    if aspect < about.x {
        span.x = aspect / about.x;
    } else {
        span.y = about.x / aspect;
    }
    span /= zoom;
    let room = span * 0.5 + 0.012;
    let centre = clamp(vec2(about.y, 0.5), min(room, vec2(0.5)), max(1.0 - room, vec2(0.5)));
    let flat_ = centre + (in.uv - 0.5) * span;
    let first = textureSample(depth, depth_sampler, flat_).r;
    let second = textureSample(depth, depth_sampler, flat_ + (first - 0.45) * sway).r;
    let uv = flat_ + ((first + second) * 0.5 - 0.45) * sway;
    let know = textureSample(depth, depth_sampler, uv).rgb;
    var rgb = textureSample(painting, painting_sampler, uv).rgb;

    let t = globals.time;
    let p = vec2(uv.x * about.x, uv.y);
    // Fires: each breathes in its own time.
    let own = hash(floor(p * 7.0)) * 30.0;
    let flicker = noise(vec2(t * 5.5 + own, own)) * 0.7 + noise(vec2(t * 13.0 + own, own + 5.0)) * 0.3;
    let breath = 0.5 + 0.5 * sin(t * 0.9 + p.x * 2.0);
    rgb *= 1.0 + know.g * glow * (flicker * 0.55 + breath * 0.25 - 0.18);

    // Fog in two sheets, warm where a fire lights it.
    let drift = vec2(t * 0.016, t * 0.003);
    let bank = cloud(p * vec2(1.7, 3.4) + drift + cloud(p * 2.3 - drift * 1.7) * 0.9);
    let wisp = cloud(p * vec2(3.1, 6.5) - drift * 2.3 + 4.0);
    let fog = smoothstep(0.42, 0.80, bank * 0.72 + wisp * 0.28) * know.b * about.w;
    let lit = mix(vec3(0.030, 0.046, 0.070), vec3(0.200, 0.085, 0.030), smoothstep(0.0, 0.7, know.g + dot(rgb, vec3(0.9, 0.4, 0.0)) * 0.8));
    rgb = mix(rgb, rgb * 0.55 + lit, fog * 0.62);

    // Sparks: small ones far away, few large ones near the eye.
    let sway_near = p - sway * 1.4;
    let far_sparks = sparks(p, 0.060, 0.030, 3.0);
    let mid_sparks = sparks(p, 0.110, 0.052, 17.0);
    let near_sparks = sparks(sway_near, 0.230, 0.088, 41.0);
    let rise = smoothstep(0.02, 0.35, p.y);
    rgb += vec3(1.0, 0.36, 0.075) * (far_sparks * 0.8 + mid_sparks * 1.5 + near_sparks * 1.9) * about.z * rise;

    // Room for words, and the edges.
    let side = smoothstep(0.62, 0.02, in.uv.x) * veil;
    rgb = mix(rgb, rgb * 0.10 + vec3(0.0010, 0.0013, 0.0022), side * 0.86);
    let q = in.uv * 2.0 - 1.0;
    rgb *= 1.0 - 0.42 * smoothstep(0.55, 1.5, dot(q, q));
    rgb = mix(rgb, vec3(0.0012, 0.0014, 0.0022), night);
    let grain = (hash(floor(in.position.xy) + fract(t) * 91.0) - 0.5) * 0.004;
    return vec4(rgb + grain, solid);
}
