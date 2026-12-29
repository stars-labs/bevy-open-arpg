// Icons of an atlas. Paintings lie in a socket: their edge is in shadow, a dark sweep shows
// how long a skill still waits. Things lie on glass that is lit by their rarity.
#import bevy_render::globals::Globals
#import bevy_ui::ui_vertex_output::UiVertexOutput

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> grid: vec4<f32>;
@group(1) @binding(1) var atlas: texture_2d<f32>;
@group(1) @binding(2) var atlas_sampler: sampler;

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.547);
}

fn rarity(k: f32) -> vec3<f32> {
    if k < 1.5 { return vec3(0.085, 0.080, 0.072); }
    if k < 2.5 { return vec3(0.030, 0.090, 0.330); }
    if k < 3.5 { return vec3(0.340, 0.168, 0.030); }
    // Legends have a light of their own: ember, frost, storm, soul, echo, holy, blood.
    if k < 4.5 { return vec3(0.620, 0.150, 0.012); }
    if k < 5.5 { return vec3(0.075, 0.260, 0.560); }
    if k < 6.5 { return vec3(0.200, 0.190, 0.640); }
    if k < 7.5 { return vec3(0.020, 0.380, 0.330); }
    if k < 8.5 { return vec3(0.330, 0.075, 0.560); }
    if k < 9.5 { return vec3(0.600, 0.370, 0.060); }
    return vec3(0.540, 0.020, 0.016);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let solid = in.border_widths.x;
    let index = in.border_widths.y;
    let wait = in.border_widths.z; // of a thing: how far the plate below it reaches
    let round_ = in.border_widths.w;
    let cold = in.border_radius.x; // of a thing: its rarity
    let flash = in.border_radius.y;
    let dim = in.border_radius.w;
    // What is closed does not light up.
    let over = in.border_radius.z * (1.0 - dim);

    let p = in.uv * 2.0 - 1.0;
    let r = length(p);
    let px = 2.0 / in.size.x;
    let cell = vec2(index % grid.x, floor(index / grid.x));
    let zoom = grid.z * (1.0 - 0.05 * over);
    let uv = (cell + 0.5 + (in.uv - 0.5) * zoom) / grid.xy;
    let picture = textureSample(atlas, atlas_sampler, uv);
    let grey = dot(picture.rgb, vec3(0.30, 0.55, 0.15));

    if grid.w > 0.5 {
        // A thing: its light on the plate of the slot, its shadow, then itself.
        let k = cold;
        var rgb = vec3(0.0);
        var a = 0.0;
        if k > 0.5 {
            let w = abs(p) / wait; // the plate reaches this far
            let far = max(max(w.x, w.y), (w.x + w.y) / 1.80);
            let light = rarity(k);
            let glow = exp(-dot(p - vec2(0.0, 0.25), p - vec2(0.0, 0.25)) * 1.5);
            let edge = smoothstep(0.45, 1.0, far);
            rgb = light * (0.02 + 0.24 * glow + 0.42 * edge * edge * edge) * (1.0 + 0.6 * over);
            if k > 3.5 {
                rgb *= 0.88 + 0.12 * sin(globals.time * 1.9 + p.y * 2.0);
            }
            a = smoothstep(1.0, 1.0 - 2.5 * px, far);
        }
        let under = textureSample(atlas, atlas_sampler, uv - vec2(0.030, 0.045) / grid.xy).a * 0.65;
        rgb *= 1.0 - under;
        let own = mix(picture.rgb, vec3(grey) * 0.35, dim) * (1.0 + 0.35 * over + flash);
        let pa = picture.a;
        let both = pa + a * (1.0 - pa);
        rgb = (own * pa + rgb * a * (1.0 - pa)) / max(both, 0.0001);
        return vec4(rgb, both * solid);
    }

    let mask = select(1.0, 1.0 - smoothstep(1.0 - 1.5 * px, 1.0 + 0.5 * px, r), round_ > 0.5);
    var rgb = picture.rgb;
    // Not learned yet: ash.
    rgb = mix(rgb, vec3(grey) * vec3(0.13, 0.125, 0.13), dim);
    // Not enough power: cold.
    rgb = mix(rgb, vec3(grey) * vec3(0.20, 0.42, 1.05), cold * 0.85);
    // What the ring takes from the light: deepest under its upper left.
    let d = select(max(abs(p.x), abs(p.y)), r, round_ > 0.5);
    let shade = length(p - vec2(0.13, 0.17));
    rgb *= mix(1.0, 0.22, smoothstep(0.62, 1.0, d));
    rgb *= mix(0.45, 1.0, smoothstep(1.10, 0.72, shade));

    if wait > 0.001 {
        // The hand of the clock, running from the top.
        let turn = fract(atan2(p.x, -p.y) / 6.28318 + 1.0);
        let gone = 1.0 - wait;
        let covered = smoothstep(gone - 0.004, gone + 0.004, turn);
        rgb = mix(rgb, vec3(grey) * vec3(0.055, 0.060, 0.080), covered);
        let hand = exp(-pow(abs(turn - gone) * 6.28318 * r * 30.0, 2.0)) * smoothstep(0.05, 0.3, r);
        rgb += vec3(1.0, 0.62, 0.26) * hand * 0.55;
    }
    rgb *= 1.0 + 0.45 * over;
    rgb += vec3(1.0, 0.62, 0.28) * over * 0.25 * smoothstep(0.55, 1.0, d);
    // Ready again: one ring of light that runs outwards.
    if flash > 0.001 {
        let wave = 1.0 - flash;
        rgb += vec3(1.0, 0.80, 0.45) * (exp(-pow((r - wave * 1.05) * 7.0, 2.0)) * 1.1 + 0.30) * flash;
    }
    return vec4(rgb, picture.a * mask * solid);
}
