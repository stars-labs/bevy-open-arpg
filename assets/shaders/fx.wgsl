// Everything that shines, smokes or lies on the ground for a moment. One draw for what
// floats and one for what lies: the kind of each square says what is painted on it.
// Colours are ready for the screen; alpha says how much of the background is covered,
// so light (alpha 0) and smoke (alpha 1) share one blend.

#import bevy_pbr::{
    mesh_view_bindings::{globals, view},
    view_transformations::position_world_to_clip,
}
#import "shaders/world.wgsl"::{cloud, hash21, noise}

struct Vertex {
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
    // Kind, seed, age 0..1, heat.
    @location(2) form: vec4<f32>,
    // Measures of a marking: length or radius, width or arc, and what else it needs.
    @location(3) more: vec4<f32>,
    @location(4) colour: vec4<f32>,
}

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) form: vec4<f32>,
    @location(2) @interpolate(flat) more: vec4<f32>,
    @location(3) colour: vec4<f32>,
    @location(4) world: vec3<f32>,
}

@vertex
fn vertex(in: Vertex) -> Out {
    var out: Out;
    var p = in.position;
    if in.form.x > 15.5 {
        // A marking lies on the ground: a little towards the eye keeps it in front of it.
        p += normalize(view.world_position.xyz - p) * 0.09;
    }
    out.position = position_world_to_clip(p);
    out.uv = in.uv;
    out.form = in.form;
    out.more = in.more;
    out.colour = in.colour;
    out.world = in.position;
    return out;
}

const TAU: f32 = 6.2831853;

fn hash22(p: vec2<f32>) -> vec2<f32> {
    return vec2(hash21(p), hash21(p + 71.7));
}

// Distance to the nearest border between cells, and a number for the cell.
fn cells(p: vec2<f32>) -> vec2<f32> {
    let i = floor(p);
    let f = fract(p);
    var near = 8.0;
    var way = vec2(0.0);
    var mine = vec2(0.0);
    for (var y = -1; y <= 1; y += 1) {
        for (var x = -1; x <= 1; x += 1) {
            let g = vec2(f32(x), f32(y));
            let r = g + hash22(i + g) - f;
            let d = dot(r, r);
            if d < near {
                near = d;
                way = r;
                mine = g;
            }
        }
    }
    var edge = 8.0;
    for (var y = -2; y <= 2; y += 1) {
        for (var x = -2; x <= 2; x += 1) {
            let g = mine + vec2(f32(x), f32(y));
            let r = g + hash22(i + g) - f;
            let gap = r - way;
            if dot(gap, gap) > 1e-5 {
                edge = min(edge, dot(0.5 * (way + r), normalize(gap)));
            }
        }
    }
    return vec2(edge, hash21(i + mine));
}

// Cracks from a blow in the middle: a few long ones that wander, and finer ones that
// begin farther out. 1 in a crack, 0 beside it.
fn fracture(p: vec2<f32>, reach: f32, seed: f32) -> f32 {
    let r = length(p);
    let turn = atan2(p.y, p.x) / TAU + 0.5;
    var open = 0.0;
    for (var level = 0; level < 2; level += 1) {
        let count = 9.0 + 12.0 * f32(level);
        let own = seed * 37.0 + f32(level) * 5.0;
        for (var k = -1; k <= 1; k += 1) {
            let id = (floor(turn * count) + f32(k) + count) % count;
            let long = reach * (0.55 + 0.45 * hash21(vec2(id, own + 3.0)));
            let begin = f32(level) * reach * (0.15 + 0.35 * hash21(vec2(id, own + 7.0)));
            if r > long || r < begin {
                continue;
            }
            let angle = (id + 0.15 + 0.7 * hash21(vec2(id, own))) / count;
            var off = turn - angle;
            off -= round(off);
            let wander = (noise(vec2(r * 1.5 + id * 13.0, own)) - 0.5) * 0.9 + (noise(vec2(r * 5.5 + id * 7.0, own + 9.0)) - 0.5) * 0.28;
            let side = abs(off * TAU * r - wander * min(r, 1.4) * 0.7);
            let share = (r - begin) / (long - begin);
            let wide = mix(0.085, 0.045, f32(level)) * (1.0 - share) * smoothstep(0.0, 0.12, share + 0.06) + 0.004;
            open = max(open, smoothstep(wide + 0.012, wide * 0.35, side));
        }
    }
    return open;
}

fn segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let along = b - a;
    return length(p - a - along * saturate(dot(p - a, along) / dot(along, along)));
}

// A letter of the old script: a stem and the branches that grow from it. How far p lies
// from its strokes; the letter is 2 high and up to 1.4 wide.
fn letter(p: vec2<f32>, number: f32) -> f32 {
    let h = hash22(vec2(number, number * 0.37 + 5.0));
    let stem = floor(h.x * 3.0) * 0.5 - 0.5;
    let out = select(stem + 0.95, stem - 0.95, stem > 0.2 || (stem > -0.2 && h.y > 0.5));
    var near = segment(p, vec2(stem, -1.0), vec2(stem, 1.0));
    for (var k = 0; k < 2; k += 1) {
        let g = hash22(vec2(number + 17.0, f32(k) * 9.0 + 1.0));
        let from_height = floor(g.x * 3.0) * 0.5 - 0.25 + f32(k) * -0.35;
        let to_height = from_height + select(-0.62, 0.62, g.y > 0.45);
        near = min(near, segment(p, vec2(stem, from_height), vec2(out, to_height)));
    }
    return near;
}

fn band(x: f32, at: f32, width: f32) -> f32 {
    let d = (x - at) / width;
    return exp(-d * d);
}

// Warm light from dark red over orange to white.
fn heat(t: f32, hue: vec3<f32>) -> vec3<f32> {
    return hue * t + hue * hue * t * t * 0.55 + vec3(0.9, 0.75, 0.5) * pow(max(t - 0.72, 0.0), 2.0) * 9.0;
}

// How far inside the outline of a blow a point lies, in metres; negative outside.
// The second number is the share of the way from the attacker to the far edge.
fn outline(kind: i32, p: vec2<f32>, more: vec4<f32>) -> vec2<f32> {
    if kind == 17 {
        return vec2(more.x - length(p), length(p) / more.x);
    }
    if kind == 18 {
        let side = more.y * 0.5 - abs(p.x);
        return vec2(min(side, min(p.y - more.z, more.x - p.y)), (p.y - more.z) / (more.x - more.z));
    }
    let r = length(p);
    let half_arc = more.y * 0.5;
    let off = abs(atan2(p.x, p.y));
    let side = select(r * sin(min(half_arc - off, 1.5)), 9.0, half_arc > 3.13);
    return vec2(min(min(more.x - r, side), r - more.z), r / more.x);
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let kind = i32(in.form.x + 0.5);
    let seed = in.form.y;
    let age = in.form.z;
    let warm = in.form.w;
    let c = in.colour.rgb;
    let cover = in.colour.a;
    let t = globals.time;
    let q = in.uv * 2.0 - 1.0;
    let r = length(q);

    switch kind {
        // A soft point of light.
        case 0: {
            let glow = max(1.0 - r, 0.0);
            return vec4(c * (glow * glow * 0.75 + pow(glow, 7.0) * 2.4), glow * glow * cover);
        }
        // A spark: bright head, thin tail. uv.y runs from tail to head.
        case 1: {
            let width = mix(0.18, 1.0, in.uv.y);
            let across = max(1.0 - abs(q.x) / width, 0.0);
            let body = across * across * smoothstep(0.0, 0.85, in.uv.y) * smoothstep(1.0, 0.90, in.uv.y);
            return vec4(c * body * (1.0 + 2.5 * across * across), body * cover);
        }
        // A puff of smoke, eaten from its edges as it ages.
        case 2: {
            let bulk = cloud(q * 1.15 + seed * 31.0 + vec2(0.0, -age * 0.5));
            let fine = cloud(q * 2.9 - seed * 17.0 + vec2(age * 0.4, -age * 0.8));
            let body = (1.0 - r * r) - (1.0 - bulk) * (0.75 + 0.75 * age) - (1.0 - fine) * 0.30 + 0.30;
            let a = smoothstep(0.0, 0.55, body) * cover;
            // Lit from above, dark below. Fire tears through the hollows of young smoke and is
            // gone long before it.
            let light = mix(0.55, 1.35, smoothstep(-0.7, 0.8, q.y + bulk * 0.9 - 0.45));
            let young = max(1.0 - age * 2.6, 0.0);
            let torn = smoothstep(0.52, 0.86, body * 0.42 + fine * 0.95 - 0.18 - 0.5 * age);
            return vec4(c * light * a + heat(0.72 * warm * torn * young * a, vec3(2.6, 0.7, 0.12)), a);
        }
        // A tongue of flame: fuel that burns away from the rim and from below, in licks.
        case 3: {
            let y = in.uv.y;
            let rise = vec2(q.x * 1.2 + seed * 40.0, y * 1.9 - age * 2.6);
            let warp = vec2(noise(rise * 1.6 + 9.0), noise(rise * 1.6 + 31.0)) - 0.5;
            let bulk = cloud(rise * 1.3 + warp * 1.2);
            let lick = noise(vec2(q.x * 4.6 + warp.x * 3.0 - seed * 23.0, y * 3.4 - age * 5.0));
            let bent = q.x + (noise(vec2(seed * 17.0, y * 1.5 - age * 2.2)) - 0.5) * 1.0 * y;
            let wide = 0.80 * pow(max(1.0 - y, 0.0), 0.62) * smoothstep(-0.04, 0.26, y) + 0.02;
            let fuel = 1.0 - abs(bent) / wide + (bulk - 0.5) * 1.5 + (lick - 0.5) * 0.8 - age * 1.15 - y * 0.30;
            let body = smoothstep(0.0, 0.52, fuel) * smoothstep(0.0, 0.07, y);
            // The rim is thin and deep, the heart bright: a flame is never one colour.
            let hot = smoothstep(0.22, 1.15, fuel) * (1.0 - age * 0.50) * (1.0 - y * 0.40);
            let peak = max(max(c.r, c.g), max(c.b, 1e-3));
            let pure = c / peak;
            let mid = mix(pure * pure * pure * 0.45, pure * 1.15, smoothstep(0.0, 0.42, hot));
            let fire = mix(mid, mix(pure, vec3(1.0, 0.92, 0.75), 0.5) * 2.3, smoothstep(0.42, 0.95, hot));
            return vec4(fire * body * min(peak, 2.4) * 0.62, body * cover);
        }
        // A splinter: a hard little facet.
        case 4: {
            let edge = 1.0 - (abs(q.x) * 1.5 + abs(q.y));
            let a = smoothstep(0.0, 0.12, edge);
            let facet = select(0.55, 1.25, q.x + q.y * 0.3 > 0.05);
            return vec4(c * facet * a, a * cover);
        }
        // The flash of a hit: a star of uneven rays.
        case 5: {
            let turn = atan2(q.y, q.x);
            let ray = noise(vec2(turn * 2.2 + seed * 50.0, seed * 9.0)) * 0.6 + noise(vec2(turn * 6.1 - seed * 20.0, 3.0)) * 0.4;
            let long = mix(0.22, 1.0, ray * ray * 1.7);
            let body = max(1.0 - r / long, 0.0);
            let core = max(1.0 - r * 2.6, 0.0);
            return vec4(c * (body * body * 1.6 + core * core * 4.0), body * cover);
        }
        // A flake of ash that turns over as it falls.
        case 6: {
            let bite = noise(q * 2.4 + seed * 60.0);
            let a = smoothstep(0.05, 0.22, 0.72 - r + (bite - 0.5) * 0.8);
            let ember = smoothstep(0.25, 0.0, abs(0.62 - r + (bite - 0.5) * 0.7)) * warm;
            return vec4(c * a + vec3(3.2, 0.7, 0.10) * ember * a, a * cover);
        }
        // A wisp of soul: a curl with a head and a long tail.
        case 7: {
            let y = in.uv.y;
            let sway = (noise(vec2(y * 2.2 - t * 1.4, seed * 30.0)) - 0.5) * 1.3 * (1.0 - y);
            let width = mix(0.03, 0.42, smoothstep(0.0, 0.92, y)) * smoothstep(1.0, 0.86, y);
            let across = abs(q.x - sway) / max(width, 1e-3);
            let veil = exp(-across * across * 1.6);
            let core = exp(-across * across * 9.0) * smoothstep(0.55, 0.92, y);
            return vec4(c * (veil * 0.9 + core * 3.0) * smoothstep(0.0, 0.25, y), veil * cover);
        }
        // The path of a blade. uv.x = age, uv.y from the hilt to the point.
        case 8: {
            let fade = pow(max(1.0 - in.uv.x, 0.0), 2.4);
            let streak = smoothstep(0.38, 0.90, noise(vec2(in.uv.x * 3.0 + seed * 20.0, in.uv.y * 17.0 + seed * 40.0)));
            let rim = smoothstep(0.70, 0.985, in.uv.y) * smoothstep(1.0, 0.985, in.uv.y);
            let body = smoothstep(0.10, 0.95, in.uv.y) * smoothstep(1.0, 0.96, in.uv.y) * (0.06 + 0.94 * streak);
            let front = exp(-in.uv.x * 9.0);
            let a = fade * (body * 0.42 + rim * (0.7 + 1.6 * front));
            return vec4(heat(a * (0.8 + warm), c), fade * body * cover);
        }
        // A shell of light around a body.
        case 9: {
            if r > 1.0 {
                return vec4(0.0);
            }
            // A ball that is seen through in its middle and bright where one looks along its skin.
            // The skin turns; it has seams, some of its fields flash, and light runs over it.
            let deep = sqrt(1.0 - r * r);
            let along = pow(1.0 - deep, 2.4) * smoothstep(1.0, 0.965, r);
            let skin = vec2(atan2(q.x, deep) + t * 0.25, asin(q.y));
            let field = cells(skin * vec2(2.4, 3.0) + seed * 9.0);
            let flash = pow(0.5 + 0.5 * sin(t * 2.3 + field.y * 40.0), 14.0);
            let seam = smoothstep(0.085, 0.0, field.x) * (0.10 + 0.70 * along + 0.55 * flash);
            let run = smoothstep(0.55, 0.92, noise(vec2(skin.x * 2.0 + q.y * 1.7, skin.y * 7.0 - t * 0.8) + seed * 23.0));
            let gleam = pow(max(dot(vec3(q, deep), vec3(-0.45, 0.62, 0.64)), 0.0), 30.0);
            let a = along * 1.3 + seam + (run * 0.24 + flash * 0.05) * (0.25 + along) + gleam * 0.4;
            return vec4(c * a, saturate(a) * cover);
        }
        // A wave cut by a blade: a crescent that tears at its ends.
        case 10: {
            let p = vec2(q.x, q.y + 0.35);
            let d = length(p * vec2(1.0, 1.25));
            let outer = 0.98;
            let inner = d - (outer - 0.42 * pow(max(cos(clamp(q.x * 1.45, -1.57, 1.57)), 0.0), 1.2));
            let rag = noise(vec2(atan2(p.x, p.y) * 5.0 + seed * 30.0, d * 6.0 - t * 7.0));
            let inside = smoothstep(0.0, 0.25, inner - (1.0 - rag) * 0.10) * smoothstep(outer, outer - 0.03, d) * step(0.0, p.y);
            let edge = smoothstep(outer - 0.13, outer - 0.02, d) * smoothstep(outer, outer - 0.02, d) * step(0.0, p.y);
            return vec4(heat(inside * 0.6 + edge * 1.1 * smoothstep(1.0, 0.5, abs(q.x)), c), inside * cover);
        }
        // A pillar of light; uv.y from the ground up.
        case 11: {
            let y = in.uv.y;
            let across = abs(q.x);
            let flow = noise(vec2(q.x * 3.0 + seed * 20.0, y * 2.2 - t * 2.8)) * 0.6 + noise(vec2(q.x * 7.0, y * 5.0 - t * 5.0)) * 0.4;
            // Strands of light in a thin veil, not a solid column.
            let strand = smoothstep(0.38, 0.85, flow);
            let veil = exp(-across * across * 5.0) * (0.16 + 0.75 * strand) + exp(-across * across * 55.0) * 0.5;
            let body = veil * (1.0 - y) * (1.0 - y) * smoothstep(0.0, 0.05, y);
            return vec4(c * body, body * cover);
        }

        // Lightning between two points; uv.y runs from one to the other.
        case 12: {
            let y = in.uv.y;
            let tick = floor(t * 24.0) + seed * 90.0;
            let ends = sqrt(max(4.0 * y * (1.0 - y), 0.0));
            let bend = (noise(vec2(y * 5.0, tick)) - 0.5) * 1.1 + (noise(vec2(y * 17.0, tick + 9.0)) - 0.5) * 0.55;
            let x = abs(q.x - bend * ends);
            let core = exp(-x * x * 260.0);
            let veil = exp(-x * 7.0) * 0.32;
            let twig = abs(q.x - (noise(vec2(y * 9.0, tick + 31.0)) - 0.5) * 1.9 * ends);
            let side = exp(-twig * twig * 520.0) * 0.45 * step(0.45, noise(vec2(y * 3.0, tick + 5.0)));
            return vec4(c * (core * 2.2 + veil + side), 0.0);
        }

        // A hole into another place: dark, with light that turns down into it.
        case 13: {
            if r > 1.0 {
                return vec4(0.0);
            }
            let turn = atan2(q.y, q.x) / TAU;
            let swirl = turn + 0.35 / (r + 0.25) - t * 0.05;
            let wind = noise(vec2(fract(swirl) * 9.0, r * 3.0 - t * 0.25)) * 0.6 + noise(vec2(fract(swirl * 2.0) * 13.0, r * 7.0 + t * 0.4)) * 0.4;
            let thread = smoothstep(0.52, 0.95, wind) * smoothstep(0.10, 0.55, r);
            let rim = pow(r, 6.0) * smoothstep(1.0, 0.94, r);
            let mist = r * r * 0.22;
            let stars = pow(noise(q * 19.0 + vec2(t * 0.05, 0.0)), 18.0) * (1.0 - r) * 9.0;
            return vec4(c * (thread * 0.75 + rim * 1.9 + mist + stars), cover * smoothstep(1.0, 0.93, r));
        }

        // ---- what lies on the ground; uv in metres, y ahead of the attacker

        // Where a blow is about to fall: sweep, ring, lane. `age` is how near it is.
        case 16, 17, 18: {
            let p = in.uv;
            let o = outline(kind, p, in.more);
            if o.x < -0.05 {
                return vec4(0.0);
            }
            let born = smoothstep(0.0, 0.10, age);
            let line = band(o.x, 0.03, 0.026) * 1.5 + band(o.x, 0.11, 0.10) * 0.30;
            // The ground cracks and glows from the attacker to the edge; when that is reached, it strikes.
            let full = age * 1.02;
            let filled = smoothstep(full, full - 0.05, o.y);
            let front = band(o.y, full, 0.028);
            let w = in.world.xz;
            let bent = w + (vec2(noise(w * 1.4), noise(w * 1.4 + 17.0)) - 0.5) * 0.7;
            let crack = smoothstep(0.085, 0.0, cells(bent * 1.6).x) * (0.55 + 0.45 * noise(w * 2.1 + t * 0.9));
            let hem = exp(-max(o.x, 0.0) * 2.6) * (0.35 + 0.9 * cloud(w * 2.2 + t * 0.12));
            let inside = smoothstep(-0.02, 0.06, o.x);
            let glow = line + (hem * 0.16 + filled * (0.030 + 0.42 * crack) + front * (0.22 + 0.5 * crack)) * inside;
            let pulse = 1.0 + 0.8 * smoothstep(0.86, 1.0, age);
            return vec4(c * glow * born * pulse, inside * (0.20 + 0.20 * filled + 0.15 * hem) * born * cover);
        }
        // Burnt ground; embers die in its cracks.
        case 19: {
            let p = in.uv / in.more.x;
            let d = length(p);
            let rag = cloud(in.uv * 1.1 + seed * 40.0);
            let a = smoothstep(1.0, 0.35, d + (rag - 0.5) * 0.7) * smoothstep(1.0, 0.75, age);
            // They glow here and there, in a crust that breaks finer and finer.
            let bent = in.uv + (vec2(noise(in.uv * 1.9 + seed * 7.0), noise(in.uv * 1.9 + 31.0)) - 0.5) * 0.6;
            let coarse = smoothstep(0.10, 0.0, cells(bent * 1.6 + seed * 20.0).x);
            let fine = smoothstep(0.10, 0.0, cells(bent * 4.4 + seed * 11.0).x);
            let alive = smoothstep(0.40, 0.75, cloud(in.uv * 0.9 + seed * 13.0) + 0.30 * (1.0 - d)) * (0.55 + 0.45 * noise(in.uv * 3.0 + t * 1.6));
            let hot = max(coarse, fine * 0.55) * alive * smoothstep(0.85, 0.15, d + (rag - 0.5) * 0.5);
            let left = hot * (exp(-age * 13.0) + 0.14 * exp(-age * 2.6)) * warm;
            return vec4(c * a * 0.05 + vec3(4.2, 0.80, 0.08) * left * 1.5, a * cover);
        }
        // Broken ground: cracks that run out from the middle, glowing at first.
        case 20: {
            let d = length(in.uv) / in.more.x;
            if d > 1.0 {
                return vec4(0.0);
            }
            let open = min(age * 14.0, 1.0);
            let old = smoothstep(1.0, 0.8, age);
            let gap = fracture(in.uv, in.more.x * open, seed);
            // The far lip of a crack catches the light.
            let lip = max(fracture(in.uv + vec2(0.035, -0.045), in.more.x * open, seed) - gap, 0.0);
            let crater = smoothstep(0.34, 0.0, d + (noise(in.uv * 2.3 + seed * 9.0) - 0.5) * 0.25);
            let hot = (gap * (1.0 - d * 0.6) + crater * 0.25) * exp(-age * 5.0) * warm;
            let dark = max(gap, crater * 0.45) * old;
            return vec4(heat(hot * 1.3, c) + vec3(0.075, 0.085, 0.12) * lip * old, dark * 0.94 * cover);
        }
        // The same along a line.
        case 21: {
            let along = in.uv.y / in.more.x;
            if along < 0.0 || along > 1.0 {
                return vec4(0.0);
            }
            let wander = (noise(vec2(in.uv.y * 1.3, seed * 50.0)) - 0.5) * 0.7 + (noise(vec2(in.uv.y * 4.1, seed * 20.0)) - 0.5) * 0.25;
            let x = in.uv.x - wander * min(along * 4.0, 1.0);
            let reached = smoothstep(along, along - 0.06, age * 9.0) ;
            let wide = in.more.y * 0.5 * (1.0 - along * along) * smoothstep(0.0, 0.08, along);
            let rag = noise(vec2(in.uv.y * 6.0, x * 5.0 + seed * 9.0));
            let gap = smoothstep(wide * 0.42, wide * 0.20, abs(x) + (rag - 0.5) * 0.18) * (1.0 - reached);
            let bent = in.uv + (vec2(noise(in.uv * 2.3), noise(in.uv * 2.3 + 40.0)) - 0.5) * 0.4;
            let plates = cells(bent * 1.9 + seed * 30.0);
            let side = smoothstep(wide * 1.7, wide * 0.5, abs(x));
            let crack = smoothstep(0.07, 0.0, plates.x) * side * (1.0 - reached);
            let old = smoothstep(1.0, 0.8, age);
            let depth = smoothstep(wide * 0.45, 0.0, abs(x));
            // The melt skins over at once: plates float on it, and it glows between them.
            let floes = cells(bent * vec2(4.6, 3.1) + seed * 12.0);
            let seams = smoothstep(0.13, 0.02, floes.x);
            let skin = mix(1.0, 0.10 + 0.90 * seams, smoothstep(0.02, 0.09, age + 0.05 * floes.y));
            let crust = 0.30 + 1.15 * cloud(in.uv * 3.6 + seed * 9.0);
            let hot = (gap * (0.25 + 0.9 * depth) * crust * skin * exp(-age * 8.5) + crack * crust * 0.8 * exp(-age * 13.0)) * warm;
            return vec4(heat(hot, c), max(gap * 0.95, crack * 0.8) * old * cover);
        }
        // Hoarfrost: feathers of ice that grow outwards and melt.
        case 22: {
            let d = length(in.uv) / in.more.x;
            let turn = atan2(in.uv.y, in.uv.x) / TAU;
            let grown = min(age * 7.0, 1.0);
            let rag = cloud(in.uv * 1.4 + seed * 30.0);
            let edge = grown - d - (1.0 - rag) * 0.22;
            let a = smoothstep(0.0, 0.16, edge) * smoothstep(1.0, 0.7, age);
            let feather = cells(vec2(turn * 34.0, d * 6.0 + seed * 9.0) + (rag - 0.5) * 2.0);
            let plates = cells(in.uv * 2.1 + seed * 20.0);
            let ice = smoothstep(0.14, 0.0, feather.x) * 0.55 + smoothstep(0.06, 0.0, plates.x) * 0.45 + 0.16 + rag * 0.14;
            let rim = band(edge, 0.04, 0.05) * (1.0 - age);
            return vec4(c * (ice * a * 0.55 + rim * 1.2), a * cover);
        }
        // A seal: rings, a star and signs that turn against each other.
        case 23: {
            let d = length(in.uv) / in.more.x;
            if d > 1.0 {
                return vec4(0.0);
            }
            let turn = atan2(in.uv.y, in.uv.x) / TAU;
            let w = 0.055 / in.more.x;
            let shown = smoothstep(0.0, 0.22, age);
            var ink = band(d, 0.97, w) + band(d, 0.80, w * 0.8) + band(d, 0.40, w * 0.8) * 0.8;
            // Letters between the two outer rings.
            let slot = (turn + t * 0.012) * 36.0;
            let small = 0.056;
            let at = vec2((fract(slot) - 0.5) / 36.0 * TAU * 0.885, d - 0.885) / small;
            ink += smoothstep(0.24, 0.10, letter(at, floor(slot) + floor(seed * 90.0))) * 0.9;
            // Two triangles that turn the other way.
            for (var k = 0; k < 2; k += 1) {
                let a = (turn - t * 0.018 + f32(k) / 6.0) * TAU;
                let wedge = abs(fract(a / TAU * 3.0) - 0.5) * TAU / 3.0;
                ink += band(d * cos(wedge), 0.40, w * 0.9) * step(d, 0.80);
            }
            let sweep = smoothstep(0.0, 0.08, shown - abs(fract(turn + seed) - 0.5) * 1.8);
            let fade = smoothstep(1.0, 0.72, age);
            let pool = exp(-d * d * 3.0) * 0.12;
            return vec4(c * (ink * sweep * (0.9 + 0.4 * noise(in.uv * 5.0 + t)) + pool) * fade, (0.18 * smoothstep(1.0, 0.9, d) + min(ink, 1.0) * 0.3) * fade * cover);
        }
        // A wave that runs outwards over the ground.
        case 24: {
            let d = length(in.uv) / in.more.x;
            let at = pow(age, 0.55);
            let rag = noise(vec2(atan2(in.uv.y, in.uv.x) * 5.0 + seed * 30.0, age * 3.0));
            let front = d - at + (rag - 0.5) * 0.05;
            let body = smoothstep(-0.34, 0.0, front) * smoothstep(0.03, 0.0, front) * step(d, 1.0);
            let fade = pow(1.0 - age, 1.4);
            return vec4(c * (body * body * 0.9 + band(front, -0.012, 0.022) * 1.6) * fade, body * fade * cover);
        }
        // Light that falls on the ground.
        case 25: {
            let d = min(length(in.uv) / in.more.x, 1.0);
            let glow = (1.0 - d) * (1.0 - d);
            return vec4(c * glow, 0.0);
        }
        // Ash or damp that a body leaves.
        case 26: {
            let d = length(in.uv) / in.more.x;
            let rag = cloud(in.uv * 2.2 + seed * 40.0);
            let grain = noise(in.uv * 17.0);
            let a = smoothstep(0.95, 0.25, d + (rag - 0.5) * 1.1) * (0.7 + 0.3 * grain) * smoothstep(1.0, 0.7, age) * smoothstep(0.0, 0.06, age);
            return vec4(c * a * cover, a * cover);
        }
        // The broken ring at the feet of somebody marked.
        case 27: {
            let radius = in.more.x;
            let d = length(in.uv) / radius;
            if d > 1.0 {
                return vec4(0.0);
            }
            let turn = atan2(in.uv.y, in.uv.x) / TAU + t * 0.06 / radius;
            let w = 0.030 / radius;
            let gaps = smoothstep(0.10, 0.16, abs(fract(turn * 5.0) - 0.5));
            let teeth = smoothstep(0.30, 0.22, abs(fract(turn * 30.0) - 0.5));
            let ink = band(d, 0.90, w) * gaps + band(d, 0.82, w * 1.5) * teeth * 0.55;
            let pool = smoothstep(1.0, 0.55, d) * 0.10 + band(d, 0.88, 0.12) * 0.12;
            let life = 0.85 + 0.15 * sin(t * 3.0 + seed * 20.0);
            return vec4(c * (ink * 1.5 + pool) * life, min(ink, 1.0) * 0.35);
        }
        // Where the hero stands: a hair of light, drawn stronger where the crowd is thick.
        case 29: {
            let d = length(in.uv) / in.more.x;
            if d > 1.0 {
                return vec4(0.0);
            }
            let ring = band(d, 0.90, 0.016 / in.more.x) + band(d, 0.90, 0.07 / in.more.x) * 0.22;
            let inside = smoothstep(0.90, 0.30, d) * 0.07;
            return vec4(c * (ring + inside), min(ring, 1.0) * 0.30 * cover);
        }
        // A ring that runs outwards: a bright crest, and the ground still ringing behind it.
        case 28: {
            let behind = in.more.y - length(in.uv);
            if behind < -0.12 || behind > 2.2 {
                return vec4(0.0);
            }
            let turn = atan2(in.uv.y, in.uv.x) / TAU;
            let rag = noise(vec2(turn * 60.0, t * 2.0 + seed * 9.0)) * 0.7 + 0.3;
            let crest = smoothstep(-0.12, 0.02, behind) * smoothstep(0.30, 0.02, behind);
            let wake = max(1.0 - max(behind, 0.0) / 2.2, 0.0);
            let ribs = band(fract(behind * 2.1), 0.5, 0.16) * wake * wake * rag;
            return vec4(c * (crest * 1.8 + ribs * 0.55 + wake * wake * 0.16), max(crest, wake * 0.6) * cover);
        }
        default: {
            return vec4(0.0);
        }
    }
}
