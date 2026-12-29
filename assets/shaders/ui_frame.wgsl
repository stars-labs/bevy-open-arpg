// Bronze borders from the atlas: corners keep their size, straight parts repeat, glass lies behind.
#import bevy_ui::ui_vertex_output::UiVertexOutput

struct Table {
    rect: array<vec4<f32>, 64>,
    cut: array<vec4<f32>, 64>,
    more: array<vec4<f32>, 64>,
}

@group(1) @binding(0) var<uniform> table: Table;
@group(1) @binding(1) var atlas: texture_2d<f32>;
@group(1) @binding(2) var atlas_sampler: sampler;

/// Texels from the edge of a border to what is not its own, between its corners.
const RIM = 100.0;

/// Where in the piece the point p of a border that is `size` long lies, all in texels.
fn along(p: f32, size: f32, low: f32, high: f32, whole: f32) -> f32 {
    if low + high <= 0.0 {
        return p / size * whole;
    }
    let k = min(1.0, size / (low + high));
    if p < low * k {
        return p / k;
    }
    if p > size - high * k {
        return whole - (size - p) / k;
    }
    let tile = whole - low - high;
    let room = max(size - low - high, 1.0);
    let count = max(round(room / tile), 1.0);
    return low + fract((p - low) / room * count) * tile;
}

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.547);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let solid = in.border_widths.x;
    let i = u32(in.border_widths.y + 0.5);
    let scale = max(in.border_widths.z, 0.01);
    let light = in.border_widths.w;
    let tint = in.border_radius.xyz;
    let glass = in.border_radius.w;
    let rect = table.rect[i];
    let cut = table.cut[i];
    let more = table.more[i];

    let size = in.size / scale;
    let p = in.uv * size;
    let texel = p * more.z;
    let far = size * more.z;
    let at = vec2(along(texel.x, far.x, cut.x, cut.z, rect.z), along(texel.y, far.y, cut.y, cut.w, rect.w));
    let whole = vec2<f32>(textureDimensions(atlas));
    // The slope of the unbroken line, so that no seam picks a smaller picture.
    let stretch = select(vec2(1.0), rect.zw / far, vec2(cut.x + cut.z <= 0.0, cut.y + cut.w <= 0.0));
    let dx = dpdx(texel) * stretch / whole;
    let dy = dpdy(texel) * stretch / whole;
    let bronze = textureSampleGrad(atlas, atlas_sampler, (rect.xy + at) / whole, dx, dy);
    var rgb = bronze.rgb * tint * light;
    var a = bronze.a;
    // Other pieces lie in the middle of a wide border.
    let e = min(at, rect.zw - at);
    if more.w > 0.0 && ((e.x >= more.w && e.y >= RIM) || (e.x >= RIM && e.y >= more.w)) {
        a = 0.0;
    }

    if glass > 0.0 {
        let half_size = size * 0.5 - more.x;
        let q = abs(p - size * 0.5);
        let d = max(max(q.x - half_size.x, q.y - half_size.y), (q.x + q.y - (half_size.x + half_size.y - more.y)) * 0.7071);
        let inside = clamp(0.5 - d * scale, 0.0, 1.0);
        // Black glass: a little lighter above, deep along the edges, with old smoke in it.
        let smoke = noise(p * 0.011) * 0.6 + noise(p * 0.037 + 7.0) * 0.4;
        let high = 1.0 - p.y / size.y;
        let edge = smoothstep(0.0, 46.0, -d);
        let body = mix(vec3(0.0035, 0.0040, 0.0060), vec3(0.0105, 0.0112, 0.0150), high * 0.55 + smoke * 0.45) * mix(0.35, 1.0, edge);
        let grain = (hash(floor(in.position.xy)) - 0.5) * 0.0012;
        // What lies over other words hides them wholly.
        let thin = glass * mix(1.0, 0.94, edge * smoke);
        let ga = inside * select(thin, 1.0, glass > 0.999);
        let both = a + ga * (1.0 - a);
        rgb = (rgb * a + (body + grain) * ga * (1.0 - a)) / max(both, 0.0001);
        a = both;
    }
    return vec4(rgb, a * solid);
}
