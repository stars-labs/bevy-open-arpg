"""The pieces of the kit. Each function fills one mesh; `PIECES` lists what is built.

Walls run along x, 4 m to a bay, 0.9 m thick, their foot on y = 0 and their middle
on the origin. `front` is +z. Broken tops, chipped corners and fallen stones come
from the piece's own random numbers, so a piece looks the same in every build.
"""

import math

import numpy as np

from shapes import (
    ASHLAR, BONE, BRONZE, CLOTH, COALS, GOLD, IRON, MARBLE, MASONRY, PLANKS, SLATES, UP, WAX,
    CORNERS, Mesh, arc, lancet, lancet_half, noise1, turn, unit,
)

BAY = 4.0
THICK = 0.9
LEAF = 0.33
FULL = 4.7

PIECES = {}


def piece(name, **meta):
    def keep(build):
        PIECES[name] = (build, meta)
        return build
    return keep


# ---- walls


def courses(rng, height, first=0.52, low=0.40, high=0.50):
    y, rows = 0.0, []
    step = first
    while y + step * 0.6 < height:
        rows.append((y, min(y + step, height) if height - y - step < 0.2 else y + step))
        y = rows[-1][1]
        step = rng.uniform(low, high)
    return rows


def masonry(m, length, height, thick=THICK, top=None, openings=(), plinth=True, band=None, through=False, x0=None):
    """A wall of squared stones: two leaves with a rubble core that shows where the top is broken.
    `top(x)` is the broken edge; an opening is (x, sill, spring, span, sharp)."""
    r = m.rng
    left = -length / 2 if x0 is None else x0
    rows = courses(r, height)
    hollow = lambda x, y: any(sill <= y and abs(x - ox) < lancet_half(y, spring, span, sharp) for ox, sill, spring, span, sharp in openings)
    crest = {}
    for i, (y0, y1) in enumerate(rows):
        foot = plinth and i == 0
        x = left
        lengths = []
        while x < left + length - 0.05:
            w = r.uniform(0.62, 1.12)
            if x == left and i % 2:
                w *= 0.55
            if left + length - x - w < 0.38:
                w = left + length - x
            lengths.append((x, x + w))
            x += w
        for a, b in lengths:
            mid, yc = (a + b) / 2, (y0 + y1) / 2
            if top is not None and yc > top(mid) + r.uniform(-0.12, 0.12):
                continue
            pieces = [(a, b)]
            for ox, sill, spring, span, sharp in openings:
                half = lancet_half(yc, spring, span, sharp) if sill <= yc else 0.0
                if half <= 0:
                    continue
                cut = []
                for p, q in pieces:
                    if q <= ox - half or p >= ox + half:
                        cut.append((p, q))
                        continue
                    if p < ox - half - 0.12:
                        cut.append((p, ox - half))
                    if q > ox + half + 0.12:
                        cut.append((ox + half, q))
                pieces = cut
            for p, q in pieces:
                jamb = any(abs(abs(e - ox) - lancet_half(yc, spring, span, sharp)) < 0.02 and sill <= yc for ox, sill, spring, span, sharp in openings for e in (p, q))
                out = 0.09 if foot else 0.0
                loose = top is not None and y1 > top((p + q) / 2) - 0.35
                k = dict(tilt=0.035 if loose else 0.006, chip=0.4 if loose else 0.10, mat=ASHLAR)
                end = p < left + 0.01 or q > left + length - 0.01
                if through or jamb or foot or end or r.random() < 0.10:
                    dz = r.normal(0, 0.012)
                    m.block((p, y0, -thick / 2 - out + dz), (q, y1, thick / 2 + out + dz), **k)
                else:
                    split = r.uniform(0.3, 0.7) * (q - p) + p if q - p > 0.95 and r.random() < 0.5 else None
                    for z0, z1 in ((thick / 2 - LEAF, thick / 2), (-thick / 2, -thick / 2 + LEAF)):
                        dz = r.normal(0, 0.014)
                        spans = [(p, split), (split, q)] if split and z0 > 0 else [(p, q)]
                        for s, t in spans:
                            m.block((s, y0, z0 + dz), (t, y1, z1 + dz), **k)
                for s in np.arange(p, q, 0.25):
                    crest[round(s / 0.25)] = max(crest.get(round(s / 0.25), 0), y1)
    if top is not None:
        for key, y in crest.items():
            x = key * 0.25 + r.uniform(0, 0.2)
            if hollow(x, y - 0.1) or x > left + length - 0.1:
                continue
            for _ in range(2):
                s = r.uniform(0.14, 0.27)
                m.stone((x + r.uniform(-0.1, 0.1), y - s * r.uniform(0.0, 0.35), r.uniform(-0.12, 0.12)), (s * 1.2, s * 0.8, s), tint=m.tone() * 0.8)
            if r.random() < 0.10:
                s = r.uniform(0.2, 0.34)
                m.stone((x, y + s * 0.25, r.choice([-1, 1]) * r.uniform(0.15, 0.3)), (s * 1.3, s * 0.8, s))
    if band:
        string(m, left, left + length, band, thick, top)
    return rows


def string(m, a, b, y, thick=THICK, top=None):
    """A projecting course that runs along both faces."""
    prof = np.array([(-0.02, 0.0), (0.085, 0.05), (0.10, 0.10), (0.045, 0.145), (-0.02, 0.16)])
    x = a
    while x < b - 0.05:
        w = min(m.rng.uniform(0.9, 1.4), b - x)
        if b - x - w < 0.4:
            w = b - x
        if (top is None or top(x + w / 2) > y + 0.25) and m.rng.random() > 0.06:
            for s in (1, -1):
                path = np.array([(x + 0.012, y, s * thick / 2), (x + w - 0.012, y, s * thick / 2)])
                loop = np.array([[(px, y + v, s * (thick / 2 + u)) for u, v in prof] for px in path[:, 0]])
                moulding(m, loop)
        x += w


def moulding(m, loops, mat=ASHLAR, tint=None):
    """A straight moulded stone between two outlines (last edge lies in the wall and is left open)."""
    a, b = np.asarray(loops[0], float), np.asarray(loops[1], float)
    seed, tone = m.rng.random(), m.tone() if tint is None else tint
    mid = (a.mean(0) + b.mean(0)) / 2
    for j in range(len(a) - 1):
        p = np.array([a[j], a[j + 1], b[j + 1], b[j]])
        n = unit(np.cross(p[1] - p[0], p[3] - p[0]))
        f = np.array([(0, 1, 2), (0, 2, 3)])
        if np.dot(n, p.mean(0) - mid) < 0:
            n, f = -n, f[:, ::-1]
        m.add(p, np.tile(n, (4, 1)), f, mat, tone, seed)
    axis = unit(b.mean(0) - a.mean(0))
    m.fan(a, -axis, mat, tone, seed)
    m.fan(b, axis, mat, tone, seed)


def coping(m, a, b, y, thick=THICK, over=0.08):
    """Sloped cap stones."""
    x = a
    while x < b - 0.05:
        w = m.rng.uniform(0.8, 1.2)
        if b - x - w < 0.45:
            w = b - x
        h = thick / 2 + over
        prof = np.array([(-h, 0.0), (-h, 0.10), (-0.10, 0.30), (0.10, 0.30), (h, 0.10), (h, 0.0)])
        dy, dz = m.rng.normal(0, 0.008), m.rng.normal(0, 0.012)
        moulding(m, [[(px, y + v + dy, z + dz) for z, v in prof] for px in (x + 0.012, x + w - 0.012)])
        x += w


def ragged(m, length, low, high, slope=0.0):
    """A broken wall top: a stepped line between two heights."""
    n = noise1(m.rng, 65, 4)
    xs = np.linspace(-length / 2, length / 2, 65)
    line = (low + high) / 2 + n * (high - low) / 2 + slope * xs / length
    return lambda x: float(np.interp(x, xs, line))


@piece("wall", variants=2)
def wall(m):
    masonry(m, BAY, FULL, band=2.62)
    coping(m, -BAY / 2, BAY / 2, FULL)


@piece("wall_ruined", variants=3)
def wall_ruined(m):
    masonry(m, BAY, FULL, top=ragged(m, BAY, 2.6, 4.9), band=2.62)


@piece("wall_low", variants=3)
def wall_low(m):
    masonry(m, BAY, 2.2, top=ragged(m, BAY, 0.45, 1.25))


@piece("wall_fall", variants=2)
def wall_fall(m):
    """From full height down to the knee: ends a standing wall."""
    r = m.rng
    xs = np.linspace(-BAY / 2, BAY / 2, 33)
    line = np.interp(xs, [-2, -1.2, 0.0, 1.1, 2], [4.5, 3.7, 2.2, 1.1, 0.5]) + noise1(r, 33, 3) * 0.45
    masonry(m, BAY, FULL, top=lambda x: float(np.interp(x, xs, line)), band=2.62)


@piece("wall_short", variants=2)
def wall_short(m):
    masonry(m, 2.0, FULL, top=ragged(m, 2.0, 2.9, 4.8), band=2.62)


@piece("wall_block", variants=1)
def corner(m):
    """A square stone post that closes corners and ends."""
    r = m.rng
    s = 1.2
    for i, (y0, y1) in enumerate(courses(r, FULL + 0.35)):
        out = 0.12 if i == 0 else 0.06 if i == 1 else 0.0
        h = s / 2 + out
        if i % 2:
            for a, b in ((-h, 0.04), (0.04, h)):
                m.block((a, y0, -h), (b, y1, h), tilt=0.004)
        else:
            for a, b in ((-h, -0.03), (-0.03, h)):
                m.block((-h, y0, a), (h, y1, b), tilt=0.004)
    y = FULL + 0.35
    h = s / 2 + 0.09
    m.block((-h, y, -h), (h, y + 0.18, h))
    m.rings([[(x * k, y + 0.18 + t, z * k) for x, z in ((h, h), (h, -h), (-h, -h), (-h, h))] for k, t in ((0.95, 0.0), (0.08, 0.62))], cap=True)


@piece("wall_block_low", variants=2)
def corner_low(m):
    r = m.rng
    s, high = 1.2, r.uniform(0.9, 1.7)
    for i, (y0, y1) in enumerate(courses(r, high)):
        out = 0.12 if i == 0 else 0.06 if i == 1 else 0.0
        h = s / 2 + out
        last = y1 > high - 0.5
        for a, b in ((-h, 0.0), (0.0, h)):
            if last and r.random() < 0.3:
                continue
            lo, hi = ((a, y0, -h), (b, y1, h)) if i % 2 else ((-h, y0, a), (h, y1, b))
            m.block(lo, hi, tilt=0.03 if last else 0.005, chip=0.4 if last else 0.1)
    for _ in range(5):
        k = r.uniform(0.15, 0.3)
        m.stone((r.uniform(-0.4, 0.4), high - 0.02, r.uniform(-0.4, 0.4)), (k * 1.2, k * 0.7, k))


def opening(m, x, sill, spring, span, sharp, thick=THICK, tracery=True, broken=0.0, hood=True):
    """Dressings of a pointed window or door: wedge stones, a hood, mullion and tracery."""
    r = m.rng
    rad = span * sharp
    top = math.degrees(math.acos((rad - span / 2) / rad))
    ring = 0.30
    for side in (-1, 1):
        cx = x + side * (rad - span / 2) * -1
        n = max(3, round(math.radians(top) * (rad + ring / 2) / 0.36))
        for i in range(n):
            if broken and r.random() < broken * (i / n):
                continue
            a, b = np.radians([top * i / n + 0.25, top * (i + 1) / n - 0.25])
            pts = []
            for q in CORNERS:  # x: inner/outer, y: along the arc, z: depth
                t = b if q[1] > 0 else a
                q_r = rad + (ring if q[0] > 0 else 0.0)
                pts.append((cx + side * q_r * math.cos(t), spring + q_r * math.sin(t), q[2] * (thick / 2 + 0.035)))
            m.hexa(pts, chip=0.05, rough=0.005, bevel=0.022)
    if hood:
        for s in (1, -1):
            line = lancet(x, spring, span + 2 * ring + 0.02, 8, (rad + ring) / (span + 2 * ring))
            path = np.column_stack([line, np.full(len(line), s * (thick / 2 + 0.03))])
            prof = np.array([(-0.01, -0.03), (0.10, -0.03), (0.13, 0.03), (0.07, 0.10), (-0.01, 0.12)]) if s > 0 else np.array([(0.01, -0.03), (-0.10, -0.03), (-0.13, 0.03), (-0.07, 0.10), (0.01, 0.12)])
            outward = np.column_stack([np.gradient(line[:, 1]), -np.gradient(line[:, 0])])
            outward = np.column_stack([-outward, np.zeros(len(line))])
            m.sweep(path, prof, outward, joints=0.7)
    if tracery:
        bar = np.array([(-0.045, -0.10), (0.045, -0.10), (0.07, 0.0), (0.045, 0.10), (-0.045, 0.10), (-0.07, 0.0)])
        half = span / 4
        flat = np.array([0.0, 0.0, 1.0])
        lines = [np.array([(x, sill, 0.0), (x, spring + 0.02, 0.0)])]
        for q in (-1, 1):
            line = lancet(x + q * half, spring - 0.05, span / 2, 7, 1.0)
            lines.append(np.column_stack([line, np.zeros(len(line))]))
        k = span * 0.2
        ring_c = (x, spring + rad * math.sin(math.radians(top)) * 0.60)
        circle = arc(ring_c, k, 0, 360, 17)
        lines.append(np.column_stack([circle, np.zeros(len(circle))]))
        for i, line in enumerate(lines):
            if broken and r.random() < broken * 1.2:
                if i == 0:
                    line = np.array([line[0], line[0] + (line[1] - line[0]) * r.uniform(0.2, 0.6)])
                else:
                    line = line[: max(3, int(len(line) * r.uniform(0.25, 0.6)))]
            m.sweep(line, bar, flat, joints=0)
    if sill > 0.3:
        h = thick / 2 + 0.10
        moulding(m, [[(px, sill + v, z) for z, v in ((-h, -0.16), (-h, -0.04), (-0.16, 0.03), (0.16, 0.03), (h, -0.04), (h, -0.16))] for px in (x - span / 2 - 0.12, x + span / 2 + 0.12)])


@piece("wall_window", variants=2)
def wall_window(m):
    hole = (0.0, 1.25, 2.75, 1.35, 1.0)
    masonry(m, BAY, FULL, openings=[hole])
    opening(m, *hole, broken=0.35)
    coping(m, -BAY / 2, BAY / 2, FULL)


@piece("wall_window_ruined", variants=2)
def wall_window_ruined(m):
    hole = (0.0, 1.25, 2.75, 1.35, 1.0)
    masonry(m, BAY, FULL, openings=[hole], top=ragged(m, BAY, 3.0, 5.0))
    opening(m, *hole, broken=0.7, hood=False)


@piece("wall_door", variants=1)
def wall_door(m):
    hole = (0.0, 0.0, 2.1, 2.1, 0.95)
    masonry(m, BAY, FULL + 0.4, openings=[hole])
    opening(m, *hole, tracery=False)
    for s in (-1, 1):
        for z in (THICK / 2 + 0.06, -THICK / 2 - 0.06):
            shaft(m, (s * 1.27, 0, z), 0.10, 2.1)
    coping(m, -BAY / 2, BAY / 2, FULL + 0.4)


@piece("wall_gap", variants=2)
def wall_gap(m):
    """A breach one can walk through, 1.8 m wide."""
    r = m.rng
    xs = np.linspace(-BAY / 2, BAY / 2, 65)
    line = np.interp(xs, [-2, -1.45, -1.0, -0.9, 0.9, 1.0, 1.4, 2], [3.6, 2.7, 1.2, -1, -1, 1.0, 2.2, 3.3]) + noise1(r, 65, 3) * 0.3
    masonry(m, BAY, FULL, top=lambda x: float(np.interp(x, xs, line)))


def shaft(m, foot, radius, height, sides=12, mat=ASHLAR):
    """A thin round column with base and capital."""
    x, y, z = foot
    prof = [(radius * 1.7, 0), (radius * 1.7, 0.10), (radius * 1.35, 0.13), (radius * 1.45, 0.18), (radius * 1.05, 0.23), (radius, 0.26)]
    prof += [(radius, height - 0.42), (radius * 1.2, height - 0.40), (radius * 1.2, height - 0.36), (radius * 1.02, height - 0.34)]
    prof += [(radius * 1.35, height - 0.20), (radius * 1.9, height - 0.10), (radius * 2.0, height - 0.09), (radius * 2.0, height)]
    m.lathe(prof, mat, sides, centre=(x, y, z))


# ---- piers and arches


def clover(theta, shafts):
    """Outline of a bundle of round shafts: distance from the middle in direction theta."""
    best = np.zeros_like(theta)
    for x, z, r in shafts:
        b = x * np.cos(theta) + z * np.sin(theta)
        d = b * b - (x * x + z * z - r * r)
        best = np.where(d > 0, np.maximum(best, b + np.sqrt(np.maximum(d, 0))), best)
    return best


def pier_loops(height, scale=1.0, count=80, capital=True, base=True):
    t = -np.arange(count) / count * 2 * math.pi
    shafts = [(0, 0, 0.50)]
    for i in range(4):
        a = i * math.pi / 2
        shafts.append((0.50 * math.cos(a), 0.50 * math.sin(a), 0.20))
        a += math.pi / 4
        shafts.append((0.47 * math.cos(a), 0.47 * math.sin(a), 0.135))
    body = clover(t, shafts) * scale
    octa = 0.80 * scale / np.maximum.reduce([np.cos((t % (math.pi / 4)) - math.pi / 8)]) * math.cos(math.pi / 8)
    loops, joints = [], []

    def put(radius, y):
        loops.append(np.stack([radius * np.cos(t), np.full(count, y), radius * np.sin(t)], 1))

    mix = lambda k: body * (1 - k) + octa * k
    if base:
        put(octa * 1.12, 0.0)
        put(octa * 1.12, 0.30)
        put(octa * 1.02, 0.36)
        put(octa * 1.02, 0.52)
        put(mix(0.75) * 1.0, 0.57)
        put(mix(0.70) * 1.02, 0.63)
        put(mix(0.45), 0.67)
        put(mix(0.35), 0.72)
        put(mix(0.40), 0.77)
        put(mix(0.08), 0.82)
        y = 0.86
    else:
        y = 0.0
    put(body, y)
    end = height - (0.72 if capital else 0.0)
    step = 0.62
    while y + step * 1.4 < end:
        y += step
        put(body, y - 0.014)
        put(body * 0.975, y)
        joints.append(len(loops) - 1)
        put(body, y + 0.014)
    put(body, end)
    if capital:
        joints.append(len(loops) - 1)
        put(body * 1.09, end + 0.03)
        put(body * 1.09, end + 0.08)
        put(body * 1.0, end + 0.11)
        put(mix(0.15) * 1.03, end + 0.26)
        put(mix(0.45) * 1.10, end + 0.40)
        put(mix(0.80) * 1.13, end + 0.50)
        put(octa * 1.10, end + 0.53)
        put(octa * 1.17, end + 0.57)
        put(octa * 1.17, end + 0.72)
    return np.array(loops), joints


def leaves(m, y, radius, count=16, size=0.2):
    """Curled leaves around a capital."""
    for i in range(count):
        a = i / count * 2 * math.pi
        c, s = math.cos(a), math.sin(a)
        out, side = np.array([c, 0, s]), np.array([-s, 0, c])
        path = [(0.0, 0.0), (0.02, 0.5), (0.09, 0.85), (0.19, 1.0), (0.24, 0.9)]
        width = [0.30, 0.42, 0.40, 0.26, 0.10]
        p, n, f = [], [], []
        for (o, h), w in zip(path, width):
            for k in (-1, 0, 1):
                p.append(np.array([0, y, 0]) + out * (radius + o * size * 1.6 + (0.03 if k == 0 else 0.0)) + UP * h * size * 1.3 + side * k * w * size)
                n.append(out * 0.8 + UP * -0.1 + side * k * 0.5)
        for r_ in range(len(path) - 1):
            for k in (0, 1):
                q = r_ * 3 + k
                f += [(q, q + 1, q + 4), (q, q + 4, q + 3)]
        p, n, f = np.array(p), np.array(n), np.array(f)
        if np.dot(np.cross(p[f[0][1]] - p[f[0][0]], p[f[0][2]] - p[f[0][0]]), out) < 0:
            f = f[:, ::-1]
        m.add(p, n, f, ASHLAR, 1.05)
        m.add(p, -np.asarray(n), f[:, ::-1], ASHLAR, 0.7)


def broken_top(m, start, height, rough=0.35, lean=0.5):
    """Cut everything added since `start` with a jagged slanted plane."""
    r = m.rng
    a = r.uniform(0, 2 * math.pi)
    waves = [(r.uniform(2, 9), r.uniform(0, 6.3), r.uniform(0, 6.3), r.uniform(0.3, 1.0)) for _ in range(6)]

    def cut(x, z):
        n = sum(w * np.sin(f * (x * math.cos(d) + z * math.sin(d)) + o) for f, d, o, w in waves) / 3
        return height + lean * (x * math.cos(a) + z * math.sin(a)) + rough * n

    for part in m.parts[start:]:
        p = part[0]
        limit = cut(p[:, 0], p[:, 2])
        part[0] = np.column_stack([p[:, 0], np.minimum(p[:, 1], limit), p[:, 2]])
    return cut


def crown(m, cut, radius, sides=26, rings=4):
    """The rough surface where a round shaft broke."""
    r = m.rng
    p = [np.array([0, cut(0, 0) + r.uniform(-0.1, 0.12), 0])]
    for k in range(1, rings + 1):
        for i in range(sides):
            a = i / sides * 2 * math.pi
            q = radius(a) * k / rings
            if k < rings:
                a += r.uniform(-0.6, 0.6) * math.pi / sides
                q *= r.uniform(0.8, 1.15)
            x, z = q * math.cos(a), q * math.sin(a)
            p.append(np.array([x, cut(x, z) + (r.normal(0, 0.035) if k < rings else 0.0), z]))
    f = [(0, 1 + (i + 1) % sides, 1 + i) for i in range(sides)]
    for k in range(rings - 1):
        for i in range(sides):
            a, b = 1 + k * sides + i, 1 + k * sides + (i + 1) % sides
            c, d = a + sides, b + sides
            f += [(a, b, d), (a, d, c)]
    p, f = np.array(p), np.array(f)
    q = p[f].reshape(-1, 3)
    n = unit(np.cross(q[1::3] - q[0::3], q[2::3] - q[0::3]))
    flip = n[:, 1] < 0
    n[flip] *= -1
    f[flip] = f[flip][:, ::-1]
    q = p[f].reshape(-1, 3)
    m.add(q, n.repeat(3, 0), np.arange(len(q)).reshape(-1, 3), ASHLAR, m.tone(0.05) * 0.95)


def pier_radius(scale=1.0):
    loops, _ = pier_loops(3.0, scale, capital=False, base=False)
    ring = loops[0]
    angle = np.arctan2(ring[:, 2], ring[:, 0])
    order = np.argsort(angle)
    dist = np.hypot(ring[order, 0], ring[order, 2])
    return lambda a: float(np.interp((a + math.pi) % (2 * math.pi) - math.pi, angle[order], dist, period=2 * math.pi)) * 0.985


@piece("pier", variants=1)
def pier(m):
    """A clustered pier, 5.4 m, with leaf capital."""
    loops, joints = pier_loops(5.4)
    m.rings(loops, joints=joints)
    leaves(m, 5.4 - 0.60, 0.62)


@piece("pier_broken", variants=3)
def pier_broken(m):
    loops, joints = pier_loops(5.4, capital=False)
    high = [3.4, 2.4, 1.6][int(m.name[-1]) - 1]
    m.rings(loops, joints=joints, cap=False)
    cut = broken_top(m, 0, high, rough=0.22, lean=0.45)
    crown(m, cut, pier_radius())


@piece("pier_stump", variants=2)
def pier_stump(m):
    loops, joints = pier_loops(3.0, capital=False)
    m.rings(loops, joints=joints, cap=False)
    cut = broken_top(m, 0, 0.98, rough=0.14, lean=0.2)
    crown(m, cut, pier_radius())


@piece("pier_drum", variants=2)
def pier_drum(m):
    """A fallen length of pier."""
    long = [1.9, 1.2][int(m.name[-1]) - 1]
    loops, joints = pier_loops(long, base=False, capital=False)
    m.rings(loops, joints=joints, cap=False)
    cut = broken_top(m, 0, long - 0.15, rough=0.12, lean=0.3)
    crown(m, cut, pier_radius())
    start = m.mark()
    ring = np.array([(pier_radius()(a) * math.cos(a), 0.0, pier_radius()(a) * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 40, endpoint=False)])
    m.fan(ring, -UP, ASHLAR)
    m.move(0, turn((0, 0, 1), math.radians(90)), (long / 2, 0.55, 0))


ORDERS = np.array([(-0.42, 0.0), (0.42, 0.0), (0.42, 0.16), (0.30, 0.19), (0.30, 0.30), (0.17, 0.34), (0.17, 0.46), (0.07, 0.52), (-0.07, 0.52), (-0.17, 0.46), (-0.17, 0.34), (-0.30, 0.30), (-0.30, 0.19), (-0.42, 0.16)])


def rib(m, line, prof, joints=0.55):
    """An arch: the profile's v points to the inside of the curve."""
    line = np.asarray(line, float)
    d = np.gradient(line, axis=0)
    inward = np.column_stack([d[:, 1], -d[:, 0], np.zeros(len(line))])
    m.sweep(np.column_stack([line, np.zeros(len(line))]), prof, inward, joints=joints)


@piece("arch", variants=1)
def arch(m):
    """Moulded arch from pier to pier, 6 m between their middles, springs at 5.4 m."""
    rib(m, lancet(0, 5.4, 6.0 - 0.3, 13, 0.8), ORDERS)
    r = m.rng
    line = lancet(0, 5.4, 6.0 - 0.3, 40, 0.8)
    peak = line[:, 1].max()
    for y0, y1 in [(y, y + 0.46) for y in np.arange(5.4, peak + 0.5, 0.46)]:
        x = -3.0
        while x < 2.95:
            w = min(r.uniform(0.6, 1.1), 3.0 - x)
            mid = x + w / 2
            over = np.interp(mid, line[:, 0], line[:, 1]) + 0.05
            if (y0 + y1) / 2 > over and r.random() > 0.02:
                m.block((x, y0, -0.36), (x + w, y1, 0.36), tilt=0.005)
            x += w
    string(m, -3.0, 3.0, peak + 0.5, 0.72)


@piece("arch_stub", variants=2)
def arch_stub(m):
    """What is left of an arch above one pier; stands on a pier's capital at 5.4 m."""
    part = [0.45, 0.28][int(m.name[-1]) - 1]
    line = lancet(3.0, 5.4, 5.7, 24, 0.8)
    rib(m, line[: int(len(line) * part)], ORDERS)
    r = m.rng
    xs = line[:, 0]
    for y0 in np.arange(5.4, 5.4 + 4.2 * part * 1.5, 0.46):
        reach = 0.75 - (y0 - 5.4) * 0.12
        x = -reach
        while x < reach:
            w = r.uniform(0.5, 0.8)
            over = np.interp(x + w / 2, xs, line[:, 1], left=0)
            if y0 + 0.23 > over + 0.05 and r.random() > 0.1:
                m.block((x, y0, -0.36), (x + w, y0 + 0.46, 0.36), tilt=0.012, chip=0.25)
            x += w


@piece("buttress", variants=2)
def buttress(m):
    """Stands before a wall (its back at z = 0), steps back twice, 5.2 m."""
    r = m.rng
    steps = [(1.15, 1.7, 0.0, 1.9), (1.05, 1.2, 1.9, 3.7), (0.95, 0.7, 3.7, 5.0)]
    for w, d, y0, y1 in steps:
        for i, (a, b) in enumerate(courses(r, y1 - y0, 0.48)):
            out = 0.08 if y0 == 0 and i == 0 else 0
            if i % 2:
                cut = d * r.uniform(0.4, 0.6)
                m.block((-w / 2 - out, y0 + a, 0), (w / 2 + out, y0 + b, cut), tilt=0.004)
                m.block((-w / 2 - out, y0 + a, cut), (w / 2 + out, y0 + b, d + out), tilt=0.004)
            else:
                cut = r.uniform(-0.15, 0.15)
                m.block((-w / 2 - out, y0 + a, 0), (cut, y0 + b, d + out), tilt=0.004)
                m.block((cut, y0 + a, 0), (w / 2 + out, y0 + b, d + out), tilt=0.004)
        nxt = next((s[1] for s in steps if s[2] == y1), 0.0)
        h = w / 2 + 0.06
        slope = [(nxt - 0.02, 0.0), (nxt - 0.02, (d - nxt) * 0.75), (d + 0.07, 0.10), (d + 0.07, 0.0)]
        moulding_solid(m, [[(x, y1 + v, z) for z, v in slope] for x in (-h, h)])


def moulding_solid(m, loops, mat=ASHLAR):
    a, b = np.asarray(loops[0], float), np.asarray(loops[1], float)
    seed, tone = m.rng.random(), m.tone()
    mid = (a.mean(0) + b.mean(0)) / 2
    k = len(a)
    for j in range(k):
        p = np.array([a[j], a[(j + 1) % k], b[(j + 1) % k], b[j]])
        n = unit(np.cross(p[1] - p[0], p[3] - p[0]))
        f = np.array([(0, 1, 2), (0, 2, 3)])
        if np.dot(n, p.mean(0) - mid) < 0:
            n, f = -n, f[:, ::-1]
        m.add(p, np.tile(n, (4, 1)), f, mat, tone, seed)
    axis = unit(b.mean(0) - a.mean(0))
    m.fan(a, -axis, mat, tone, seed)
    m.fan(b, axis, mat, tone, seed)


@piece("pinnacle", variants=1)
def pinnacle(m):
    """A gothic spirelet, 2.6 m, for the top of buttresses and gates."""
    q = 0.36
    m.block((-q, 0, -q), (q, 0.75, q))
    for i in range(4):
        m_start = m.mark()
        m.extrude([(-q, 0), (q, 0), (q, 0.1), (0, 0.72), (-q, 0.1)], 0.10, bevel=0.02)
        m.move(m_start, turn(UP, i * math.pi / 2), np.array([math.sin(i * math.pi / 2), 0, math.cos(i * math.pi / 2)]) * q + UP * 0.62)
    m.rings([[(x * k, y, z * k) for x, z in ((q, q), (q, -q), (-q, -q), (-q, q))] for k, y in ((0.86, 0.75), (0.10, 2.35), (0.10, 2.40))])
    for i in range(4):
        for j in range(6):
            y = 0.95 + j * 0.23
            k = 0.86 - (y - 0.75) / 1.6 * 0.76
            a = i * math.pi / 2 + math.pi / 4
            m.stone(np.array([math.cos(a), 0, math.sin(a)]) * q * k * 1.44 + UP * y, (0.10, 0.09, 0.10), facets=8)
    m.lathe([(0.05, 2.36), (0.13, 2.44), (0.15, 2.52), (0.05, 2.62)], sides=8)


@piece("parapet", variants=2)
def parapet(m):
    """Breast-high wall with a sloped cap."""
    masonry(m, BAY, 0.92, thick=0.5, through=True)
    coping(m, -BAY / 2, BAY / 2, 0.92, 0.5, 0.06)


@piece("rampart", variants=2)
def rampart(m):
    """Fortress wall with battlements: battered foot, arrow slit."""
    r = m.rng
    masonry(m, BAY, 4.2, thick=1.3, openings=[(0.0, 1.5, 2.5, 0.22, 1.2)], through=True)
    for s in (1, -1):
        for a, b in ((-2, -0.7), (-0.7, 0.65), (0.65, 2)):
            moulding_solid(m, [[(x, y, s * z) for z, y in ((0.6, 0.0), (0.95, 0.0), (0.66, 0.95), (0.6, 0.95))] for x in (a + 0.01, b - 0.01)])
    string(m, -2, 2, 4.2, 1.3)
    for x in (-1.5, 0.5):
        for a, b in ((x - 0.5, x + 0.05), (x + 0.05, x + 0.55)):
            m.block((a, 4.36, 0.2), (b, 4.86, 0.72), chip=0.2)
            m.block((a, 4.86, 0.2), (b, 5.30, 0.72), chip=0.25)
        moulding_solid(m, [[(px, 5.30 + v, z) for z, v in ((0.12, 0), (0.12, 0.05), (0.46, 0.24), (0.80, 0.05), (0.80, 0))] for px in (x - 0.56, x + 0.61)])


# ---- floors and steps


@piece("steps", variants=1)
def steps(m):
    """Stairs 4 m wide that climb 1.7 m over 3.4 m towards -z; their foot is at z = 1.7."""
    n = 10
    rise, tread = 1.7 / n, 3.4 / n
    for i in range(n):
        z = 1.7 - i * tread
        x = -2.0
        while x < 1.95:
            w = m.rng.uniform(1.0, 1.7)
            if 2.0 - x - w < 0.6:
                w = 2.0 - x
            m.block((x, i * rise - 0.12, z - tread - 0.10), (x + w, (i + 1) * rise, z + 0.03), tilt=0.004, bevel=0.03, chip=0.2)
            x += w


@piece("step_cheek", variants=1)
def step_cheek(m):
    """Side wall of the stairs: a stepped parapet along z."""
    n = 5
    for i in range(n):
        z1 = 1.8 - i * 0.72
        y = (i + 1) * 0.34
        m.block((-0.24, -0.1, z1 - 0.72), (0.24, y + 0.30, z1), tilt=0.004)
        m.block((-0.31, y + 0.30, z1 - 0.74), (0.31, y + 0.46, z1 + 0.02), tilt=0.004)
    m.block((-0.36, 0, 1.8), (0.36, 1.05, 2.5))
    m.block((-0.42, 1.05, 1.74), (0.42, 1.22, 2.56))
    m.lathe([(0.10, 1.22), (0.24, 1.32), (0.30, 1.48), (0.24, 1.66), (0.08, 1.74)], sides=14, centre=(0, 0, 2.15))


@piece("slabs", variants=3, soft=True)
def slabs(m):
    """A 4 m patch of worn floor slabs with gaps and lifted corners. Thin: one walks over it."""
    r = m.rng
    x = -2.0
    while x < 1.9:
        w = r.uniform(0.7, 1.15)
        if 2.0 - x - w < 0.5:
            w = 2.0 - x
        z = -2.0 + r.uniform(-0.4, 0)
        while z < 1.9:
            d = r.uniform(0.7, 1.5)
            mid = np.array([x + w / 2, z + d / 2])
            edge = max(abs(mid[0]), abs(mid[1])) / 2.0
            if r.random() > (edge**3) * 0.8:
                y = r.uniform(-0.01, 0.035)
                m.block((x + 0.012, -0.14, z + 0.012), (x + w - 0.012, y, z + d - 0.012), tilt=0.022, bevel=0.03, chip=0.6, rough=0.035, tint=r.uniform(0.62, 0.84))
            z += d
        x += w


@piece("dais", variants=1)
def dais(m):
    """Round stepped platform, 5.2 m across, 0.36 m high."""
    for radius, y0, y1 in ((2.6, 0.0, 0.18), (2.1, 0.18, 0.36)):
        n = round(2 * math.pi * radius / 1.05)
        for i in range(n):
            a, b = (i + 0.012) / n * 2 * math.pi, (i + 0.988) / n * 2 * math.pi
            pts = [((radius if q[0] > 0 else radius - 0.75) * math.cos(b if q[2] > 0 else a), y1 if q[1] > 0 else y0 - 0.05, (radius if q[0] > 0 else radius - 0.75) * math.sin(b if q[2] > 0 else a)) for q in CORNERS]
            m.hexa(pts, rough=0.004, chip=0.12)
    for radius in (1.35, 0.68):
        n = round(2 * math.pi * radius / 0.9)
        for i in range(n):
            a, b = (i + 0.012) / n * 2 * math.pi, (i + 0.988) / n * 2 * math.pi
            lo = 0.02 if radius < 1 else 0.68
            pts = [((radius if q[0] > 0 else lo) * math.cos(b if q[2] > 0 else a), 0.355 if q[1] > 0 else 0.2, (radius if q[0] > 0 else lo) * math.sin(b if q[2] > 0 else a)) for q in CORNERS]
            m.hexa(pts, rough=0.004, bevel=0.018, chip=0.05)


# ---- rubble


@piece("rubble", variants=4)
def rubble(m):
    k = int(m.name[-1]) - 1
    spread, height, count = [((3.4, 2.2), 0.95, 74), ((2.2, 1.7), 0.60, 46), ((4.2, 1.5), 0.55, 66), ((1.4, 1.2), 0.35, 26)][k]
    m.heap(spread, height, count, sizes=(0.10, 0.62 if k < 1 else 0.48), blocks=0.5)


@piece("scatter", variants=3, soft=True)
def scatter(m):
    """Loose small stones, walked over."""
    r = m.rng
    for i in range(26):
        s = r.uniform(0.05, 0.17) * (1.4 if r.random() < 0.12 else 1)
        a, q = r.uniform(0, 6.3), 1.5 * math.sqrt(r.random())
        m.stone((q * math.cos(a), s * 0.2, q * math.sin(a)), (s * 1.3, s * 0.7, s), facets=8)


@piece("blocks", variants=2)
def blocks(m):
    """A few squared stones where they fell."""
    r = m.rng
    for _ in range(5):
        h = np.array([r.uniform(0.3, 0.55), r.uniform(0.19, 0.25), r.uniform(0.2, 0.3)])
        at = np.array([r.uniform(-0.9, 0.9), h[1] * 0.8, r.uniform(-0.7, 0.7)])
        c = CORNERS * h @ turn((r.normal(), 0.2, r.normal()), r.normal(0, 0.18)).T @ turn(UP, r.uniform(0, 6.3)).T + at
        m.hexa(c, chip=0.3, rough=0.016)
    for _ in range(8):
        s = r.uniform(0.08, 0.2)
        m.stone((r.uniform(-1.2, 1.2), s * 0.25, r.uniform(-1, 1)), (s * 1.3, s * 0.8, s))


# ---- graves


def stone_slab(m, outline, depth, foot=True):
    m.extrude(outline, depth, bevel=0.028)
    if foot:
        w = max(p[0] for p in outline) + 0.09
        m.block((-w, -0.05, -depth / 2 - 0.10), (w, 0.14, depth / 2 + 0.10), chip=0.2)


@piece("grave", variants=5)
def grave(m):
    k = int(m.name[-1])
    if k == 1:  # round head
        o = [(-0.34, 0), (0.34, 0), (0.34, 0.75), *arc((0, 0.75), 0.34, 8, 172, 9), (-0.34, 0.75)]
        stone_slab(m, o, 0.17)
    elif k == 2:  # pointed
        line = lancet(0, 0.72, 0.72, 6)[::-1]
        stone_slab(m, [(-0.36, 0), (0.36, 0), *line], 0.18)
        cross_relief(m, 0.78, 0.30, 0.115)
    elif k == 3:  # shouldered
        o = [(-0.38, 0), (0.38, 0), (0.38, 0.82), (0.24, 0.86), *arc((0, 0.88), 0.22, 10, 170, 7), (-0.24, 0.86), (-0.38, 0.82)]
        stone_slab(m, o, 0.16)
    elif k == 4:  # wheel cross
        w, a = 0.10, 0.46
        o = [(-w * 1.35, 0), (w * 1.35, 0), (w, 0.95 - w), (a, 0.95 - w * 1.2), (a, 0.95 + w * 1.2), (w, 0.95 + w), (w * 1.15, 1.45), (-w * 1.15, 1.45), (-w, 0.95 + w), (-a, 0.95 + w * 1.2), (-a, 0.95 - w * 1.2), (-w, 0.95 - w)]
        extrude_cross(m, o, 0.16)
        ring = arc((0, 0.95), 0.30, 0, 360, 25)
        m.sweep(np.column_stack([ring, np.zeros(len(ring))]), [(-0.05, -0.05), (0.05, -0.05), (0.05, 0.05), (-0.05, 0.05)], (0, 0, 1))
        m.block((-0.30, -0.05, -0.24), (0.30, 0.20, 0.24))
        m.block((-0.21, 0.20, -0.16), (0.21, 0.36, 0.16))
    else:  # broken off
        o = [(-0.36, 0), (0.36, 0), (0.36, 0.42), (0.16, 0.56), (0.02, 0.44), (-0.15, 0.66), (-0.36, 0.60)]
        stone_slab(m, o, 0.17)
        m.stone((0.45, 0.06, 0.4), (0.5, 0.15, 0.4))


def extrude_cross(m, o, depth):
    """Outlines that are not star-shaped: build the cross from bars."""
    d = depth / 2
    m.block((-0.12, 0.0, -d), (0.12, 1.45, d), rough=0.006)
    m.block((-0.47, 0.84, -d * 0.96), (-0.10, 1.06, d * 0.96), rough=0.006)
    m.block((0.10, 0.84, -d * 0.96), (0.47, 1.06, d * 0.96), rough=0.006)


def cross_relief(m, y, size, z):
    m.block((-size * 0.13, y - size * 0.75, 0), (size * 0.13, y + size * 0.6, z), rough=0.002, bevel=0.012, chip=0)
    m.block((-size * 0.45, y + size * 0.05, 0), (size * 0.45, y + size * 0.3, z), rough=0.002, bevel=0.012, chip=0)


@piece("tomb", variants=2)
def tomb(m):
    """A chest tomb; the second one stands open."""
    k = int(m.name[-1])
    m.block((-1.15, 0, -0.62), (1.15, 0.16, 0.62), chip=0.2)
    m.block((-1.05, 0.16, -0.52), (1.05, 0.26, 0.52))
    if k == 1:
        m.block((-0.98, 0.26, -0.46), (0.98, 0.86, 0.46), rough=0.004)
    else:
        for lo, hi in (((-0.98, 0.26, 0.32), (0.98, 0.86, 0.46)), ((-0.98, 0.26, -0.46), (0.98, 0.86, -0.32)), ((-0.98, 0.26, -0.32), (-0.82, 0.86, 0.32)), ((0.82, 0.26, -0.32), (0.98, 0.86, 0.32))):
            m.block(lo, hi, rough=0.004)
        m.block((-0.85, 0.26, -0.34), (0.85, 0.32, 0.34), tint=np.array([0.12, 0.12, 0.13]))
    for s in (1, -1):
        for i in range(4):
            x = -0.72 + i * 0.48
            line = lancet(x, 0.58, 0.34, 5)
            pts = [(x - 0.17, 0.32), *line, (x + 0.17, 0.32)]
            m.sweep(np.column_stack([pts, np.full(len(pts), s * 0.47)]), [(-0.022, -0.02), (0.022, -0.02), (0.022, 0.03), (-0.022, 0.03)], (0, 0, s))
        for i in range(5):
            x = -0.96 + i * 0.48
            m.block((x - 0.05, 0.26, s * 0.44), (x + 0.05, 0.86, s * 0.515), rough=0.002, bevel=0.012, chip=0)
    start = m.mark()
    lid = [(-1.12, 0.0), (1.12, 0.0), (1.12, 0.10), (1.02, 0.16), (-1.02, 0.16), (-1.12, 0.10)]
    loops = [[(x, y, z * w) for x, z in ((1.12 * l, 0.6), (1.12 * l, -0.6), (-1.12 * l, -0.6), (-1.12 * l, 0.6))] for l, w, y in ((0.98, 0.98, 0.0), (1.0, 1.0, 0.03), (1.0, 1.0, 0.11), (0.93, 0.86, 0.17), (0.90, 0.82, 0.17), (0.86, 0.30, 0.30))]
    m.rings(loops)
    m.fan([(1.1, 0, 0.59), (1.1, 0, -0.59), (-1.1, 0, -0.59), (-1.1, 0, 0.59)], -UP, ASHLAR, 0.5)
    m.block((-0.55, 0.27, -0.05), (0.75, 0.35, 0.05), rough=0.003, chip=0)
    m.block((0.25, 0.265, -0.30), (0.37, 0.34, 0.30), rough=0.003, chip=0)
    if k == 1:
        m.move(start, None, (0, 0.86, 0))
    else:
        m.move(start, turn((1, 0, 0), math.radians(38)) @ turn(UP, math.radians(9)), (0.2, 0.60, 0.72))


# ---- ironwork, fire, timber


@piece("fence", variants=2)
def fence(m):
    """Iron railing, 3 m, on a stone kerb."""
    r = m.rng
    k = int(m.name[-1])
    x = -1.5
    while x < 1.45:
        w = min(r.uniform(0.8, 1.2), 1.5 - x)
        if 1.5 - x - w < 0.3:
            w = 1.5 - x
        m.block((x, -0.05, -0.16), (x + w, 0.20, 0.16), chip=0.2)
        x += w
    for y in (0.42, 1.28):
        m.beam((-1.5, y, 0), (1.5, y, 0), 0.05, 0.035, IRON, 0.006)
    for i in range(16):
        x = -1.41 + i * 0.188
        if k == 2 and r.random() < 0.25:
            continue
        lean = r.normal(0, 0.05 if k == 2 else 0.006)
        top = 1.55 if i % 5 else 1.72
        m.rod([(x, 0.18, 0), (x + lean * 0.4, 0.9, 0), (x + lean, top, 0)], 0.017, IRON, 5)
        m.rod([(x + lean, top - 0.01, 0), (x + lean, top + 0.05, 0), (x + lean, top + 0.17, 0)], [0.018, 0.038, 0.002], IRON, 4)


@piece("fence_post", variants=1)
def fence_post(m):
    m.block((-0.26, 0, -0.26), (0.26, 0.24, 0.26))
    for y0, y1 in ((0.24, 0.82), (0.82, 1.42)):
        m.block((-0.20, y0, -0.20), (0.20, y1, 0.20))
    m.block((-0.27, 1.42, -0.27), (0.27, 1.54, 0.27))
    m.rings([[(x * k, y, z * k) for x, z in ((0.24, 0.24), (0.24, -0.24), (-0.24, -0.24), (-0.24, 0.24))] for k, y in ((1, 1.54), (0.05, 1.90))])


@piece("brazier", variants=1, fire=(0, 1.12, 0))
def brazier(m):
    """Iron fire bowl on three legs, 1.1 m."""
    for i in range(3):
        a = i * 2 * math.pi / 3 + 0.4
        d = np.array([math.cos(a), 0, math.sin(a)])
        m.rod([d * 0.40, d * 0.33 + UP * 0.06, d * 0.17 + UP * 0.45, d * 0.24 + UP * 0.80, d * 0.44 + UP * 1.02, d * 0.50 + UP * 1.16], [0.032, 0.028, 0.026, 0.026, 0.022, 0.012], IRON, 6)
        m.lathe([(0.055, 0), (0.06, 0.02), (0.03, 0.05)], IRON, 8, centre=d * 0.40, tint=1.0)
    ring = arc((0, 0), 0.18, 0, 360, 17)
    m.rod(np.column_stack([ring[:, 0], np.full(17, 0.45), ring[:, 1]]), 0.02, IRON, 5, cap=False)
    bowl = [(0.05, 0.70), (0.20, 0.72), (0.34, 0.82), (0.42, 0.98), (0.45, 1.00), (0.45, 1.04), (0.40, 1.04), (0.38, 0.98)]
    m.lathe(bowl, IRON, 20, tint=1.1, cap=False)
    m.lathe([(0.39, 0.97), (0.2, 1.0), (0.01, 1.02)], COALS, 16, tint=0.55, cap=False, wobble=0.06)
    coals(m, (0, 0.96, 0), 0.34, 30)


def coals(m, at, radius, count):
    r = m.rng
    for i in range(count):
        a, q = r.uniform(0, 6.3), radius * math.sqrt(r.random())
        s = r.uniform(0.07, 0.13)
        m.stone(np.array([q * math.cos(a), 0.06 * (1 - q / radius) + r.uniform(0, 0.03), q * math.sin(a)]) + at, (s * 1.2, s * 0.8, s), COALS, tint=r.uniform(0.7, 1.3), facets=8)


def burning_logs(m, at, radius, count):
    """Charred billets thrown across each other."""
    r = m.rng
    for i in range(count):
        a = r.uniform(0, 6.3)
        d = np.array([math.cos(a), 0, math.sin(a)])
        side = np.array([-d[2], 0, d[0]]) * r.uniform(-0.45, 0.45) * radius
        half = d * radius * r.uniform(0.6, 1.0)
        lift = UP * (0.03 + 0.05 * i / count)
        tilt = UP * r.uniform(-0.05, 0.16)
        thick = r.uniform(0.07, 0.12)
        m.rod([at + side - half + lift, at + side + lift + tilt * 0.5, at + side + half + lift + tilt], [thick * 0.5, thick * 0.55, thick * 0.45], COALS, 6, tint=r.uniform(0.45, 0.8))


@piece("firebowl", variants=1, fire=(0, 1.55, 0))
def firebowl(m):
    """The great stone fire bowl of the abbey, 2 m across, on a turned foot."""
    for i in range(8):
        a, b = (i + 0.01) / 8 * 2 * math.pi, (i + 0.99) / 8 * 2 * math.pi
        m.hexa([((0.95 if q[0] > 0 else 0.3) * math.cos(b if q[2] > 0 else a), 0.22 if q[1] > 0 else 0.0, (0.95 if q[0] > 0 else 0.3) * math.sin(b if q[2] > 0 else a)) for q in CORNERS], rough=0.004)
    m.lathe([(0.70, 0.22), (0.70, 0.32), (0.58, 0.38), (0.62, 0.46), (0.40, 0.54), (0.34, 0.66), (0.36, 0.78), (0.52, 0.86), (0.80, 0.98), (1.00, 1.18), (1.06, 1.34), (1.10, 1.36), (1.10, 1.46), (0.98, 1.46), (0.93, 1.38)], ASHLAR, 32, cap=False)
    m.lathe([(0.95, 1.36), (0.6, 1.41), (0.01, 1.45)], COALS, 24, tint=0.55, cap=False, wobble=0.05)
    for i in range(8):
        a = i / 8 * 2 * math.pi
        m.stone((1.02 * math.cos(a), 1.22, 1.02 * math.sin(a)), (0.16, 0.2, 0.16), BRONZE, facets=9)
    coals(m, (0, 1.36, 0), 0.86, 90)
    burning_logs(m, (0, 1.42, 0), 0.62, 9)


@piece("lamp_post", variants=1, fire=(0.42, 2.02, 0))
def lamp_post(m):
    """Iron post with a hanging lantern."""
    m.block((-0.24, -0.05, -0.24), (0.24, 0.22, 0.24))
    m.rod([(0, 0.2, 0), (0, 2.45, 0), (0.05, 2.62, 0), (0.2, 2.70, 0), (0.42, 2.60, 0), (0.44, 2.50, 0)], [0.045, 0.036, 0.032, 0.028, 0.022, 0.014], IRON, 7)
    m.rod([(0, 2.1, 0), (0.12, 2.3, 0), (0.20, 2.66, 0)], 0.016, IRON, 5)
    lantern(m, (0.42, 1.85, 0))


def lantern(m, at):
    x, y, z = at
    m.lathe([(0.12, 0.0), (0.13, 0.03), (0.09, 0.05)], BRONZE, 6, centre=at)
    for i in range(6):
        a = i / 6 * 2 * math.pi
        d = np.array([math.cos(a), 0, math.sin(a)]) * 0.115
        m.rod([np.array(at) + d + UP * 0.03, np.array(at) + d + UP * 0.40], 0.009, BRONZE, 4)
    m.lathe([(0.145, 0.39), (0.145, 0.42), (0.06, 0.53), (0.02, 0.58)], BRONZE, 6, centre=at)
    m.rod([(x, y + 0.56, z), (x, y + 0.68, z)], 0.008, IRON, 4)
    m.lathe([(0.035, 0.05), (0.035, 0.20), (0.01, 0.21)], WAX, 8, centre=at)


@piece("candles", variants=2, soft=True, fire=(0, 0.34, 0))
def candles(m):
    r = m.rng
    m.lathe([(0.42, 0.0), (0.38, 0.018), (0.02, 0.03)], WAX, 18, wobble=0.12, tint=0.9)
    for i in range(9):
        a, q = i * 2.4, 0.33 * math.sqrt((i + 0.4) / 9)
        h = r.uniform(0.10, 0.36) * (1.15 - q)
        k = r.uniform(0.026, 0.045)
        m.lathe([(k * 1.8, 0.0), (k * 1.15, 0.03), (k, h), (k * 0.6, h + 0.004), (k * 0.4, h - 0.01)], WAX, 9, centre=(q * math.cos(a), 0.012, q * math.sin(a)), wobble=0.05)


@piece("banner", variants=2, soft=True)
def banner(m):
    """Torn cloth that hangs on a wall from 3.9 m, its back at z = 0."""
    r = m.rng
    m.rod([(-0.72, 3.9, 0.12), (0.72, 3.9, 0.12)], 0.028, IRON, 6)
    for x in (-0.6, 0.6):
        m.rod([(x, 3.9, 0.12), (x, 3.98, 0.0)], 0.02, IRON, 5)
    for x in (-0.76, 0.76):
        m.stone((x, 3.9, 0.12), (0.1, 0.1, 0.1), BRONZE)
    nx, ny = 11, 18
    tear = noise1(r, nx, 3) * 0.45
    p, uv = [], []
    for j in range(ny):
        for i in range(nx):
            u, v = i / (nx - 1), j / (ny - 1)
            long = 2.35 + tear[i] - 0.35 * abs(u - 0.5) * 2
            wave = 0.05 * math.sin(u * 9 + v * 2) * (0.3 + v) + 0.02 * math.sin(v * 11)
            p.append(((u - 0.5) * 1.25 * (1 - 0.06 * v), 3.88 - v * long, 0.13 + wave))
            uv.append((u * 1.25, v * 2.4))
    sheet(m, np.array(p), np.array(uv), nx, ny, CLOTH, np.array([0.62, 0.16, 0.12]))


def sheet(m, p, uv, nx, ny, mat, tint):
    g = p.reshape(ny, nx, 3)
    n = unit(np.cross(np.gradient(g, axis=1), np.gradient(g, axis=0))).reshape(-1, 3)
    f = []
    for j in range(ny - 1):
        for i in range(nx - 1):
            a = j * nx + i
            f += [(a, a + 1, a + nx + 1), (a, a + nx + 1, a + nx)]
    f = np.array(f)
    if np.dot(np.cross(p[f[0][1]] - p[f[0][0]], p[f[0][2]] - p[f[0][0]]), n[f[0][0]]) < 0:
        f = f[:, ::-1]
    m.add(p, n, f, mat, tint, uv=uv)
    m.add(p - n * 0.006, -n, f[:, ::-1], mat, np.asarray(tint) * 0.7, uv=uv)


def barrel_at(m, at, lie=False):
    start = m.mark()
    prof = [(0.25, 0.0), (0.29, 0.14), (0.315, 0.30), (0.325, 0.44), (0.315, 0.58), (0.29, 0.74), (0.25, 0.88)]
    m.lathe(prof, PLANKS, 16, wrap=2.0, cap=False)
    m.lathe([(0.25, 0.88), (0.235, 0.88), (0.235, 0.845), (0.01, 0.845)], PLANKS, 16, tint=0.8, cap=False)
    m.lathe([(0.01, 0.03), (0.24, 0.03), (0.25, 0.0)], PLANKS, 16, tint=0.6, cap=False)
    for y in (0.10, 0.28, 0.60, 0.78):
        q = np.interp(y, [p[1] for p in prof], [p[0] for p in prof]) + 0.004
        m.lathe([(q, y - 0.028), (q + 0.008, y - 0.026), (q + 0.008, y + 0.026), (q, y + 0.028)], IRON, 16, cap=False)
    m.move(start, turn((0, 0, 1), math.pi / 2) @ turn(UP, m.rng.uniform(0, 6)) if lie else turn(UP, m.rng.uniform(0, 6)), np.asarray(at) + (np.array([0.44, 0.32, 0]) if lie else 0))


def crate_at(m, at, s=0.7, spin=0.0):
    start = m.mark()
    h = s / 2
    for axis in range(3):
        for side in (-1, 1):
            for k in range(4):
                t = -h + 0.03 + (k + 0.5) * (s - 0.06) / 4
                w = (s - 0.06) / 4 - 0.008
                a, b = [0.0] * 3, [0.0] * 3
                u, v = (axis + 1) % 3, (axis + 2) % 3
                if axis == 1:
                    u, v = 0, 2
                a[axis] = b[axis] = side * (h - 0.02)
                a[u], b[u] = -h + 0.02, h - 0.02
                a[v] = b[v] = t
                thick, wide = (0.03, w) if axis != 1 else (w, 0.03)
                m.beam(a, b, wide if axis == 2 or axis == 1 else thick, thick if axis == 2 or axis == 1 else wide, PLANKS, 0.006)
            for t in (-h + 0.04, h - 0.04):
                a, b = [0.0] * 3, [0.0] * 3
                u, v = (axis + 1) % 3, (axis + 2) % 3
                a[axis] = b[axis] = side * (h + 0.008)
                a[u] = b[u] = t
                a[v], b[v] = -h, h
                m.beam(a, b, 0.075, 0.03, PLANKS, 0.006, tint=1.12, roll=0 if axis != 1 else math.pi / 2)
    m.move(start, turn(UP, spin), np.asarray(at) + UP * h)


@piece("stores", variants=3)
def stores(m):
    """Barrels and crates."""
    k = int(m.name[-1])
    if k == 1:
        barrel_at(m, (-0.42, 0, 0.05))
        barrel_at(m, (0.30, 0, -0.18))
        barrel_at(m, (0.05, 0, 0.52), lie=True)
    elif k == 2:
        crate_at(m, (-0.38, 0, 0), 0.78, 0.15)
        crate_at(m, (0.48, 0, 0.12), 0.62, -0.3)
        crate_at(m, (-0.30, 0.79, 0.02), 0.55, 0.6)
    else:
        crate_at(m, (0.35, 0, 0), 0.72, 0.5)
        barrel_at(m, (-0.42, 0, 0.1))


@piece("cart", variants=1)
def cart(m):
    """A pilgrim's cart with a broken wheel, tipped on its side corner."""
    r = m.rng
    for i in range(6):
        m.beam((-1.15, 0.78, -0.55 + i * 0.22), (1.05, 0.78, -0.55 + i * 0.22), 0.21, 0.035, warp=r.normal(0, 0.01))
    for z in (-0.68, 0.68):
        m.beam((-1.3, 0.72, z), (2.4, 0.66, z * 0.7), 0.085, 0.10)
        for y in (0.93, 1.13):
            m.beam((-1.18, y, z), (1.08, y, z), 0.03, 0.16)
        for x in (-1.1, 0, 1.0):
            m.beam((x, 0.7, z * 1.03), (x, 1.24, z * 1.03), 0.06, 0.05)
    m.beam((-0.1, 0.56, -0.95), (-0.1, 0.56, 0.95), 0.10, 0.10)
    wheel(m, (-0.1, 0.56, 0.86), 0.56, 10, ())
    m.move(0, turn((1, 0, 0), math.radians(-13)) @ turn((0, 0, 1), math.radians(-5)), (0, -0.06, 0))
    start = m.mark()
    wheel(m, (0, 0, 0), 0.56, 10, (1, 2, 5))
    m.move(start, turn((1, 0, 0), math.radians(84)), (0.5, 0.09, -1.45))


def wheel(m, at, radius, spokes, missing):
    start = m.mark()
    ring = arc((0, 0), radius - 0.05, 0, 360, 25)
    m.sweep(np.column_stack([ring, np.zeros(25)]), [(-0.05, -0.04), (0.05, -0.04), (0.05, 0.04), (-0.05, 0.04)], (0, 0, 1), PLANKS, uv=True, cap=False)
    ring = arc((0, 0), radius, 0, 360, 25)
    m.sweep(np.column_stack([ring, np.zeros(25)]), [(-0.006, -0.042), (0.006, -0.042), (0.006, 0.042), (-0.006, 0.042)], (0, 0, 1), IRON, uv=True, cap=False)
    for i in range(spokes):
        if i in missing:
            continue
        a = i / spokes * 2 * math.pi
        d = np.array([math.cos(a), math.sin(a), 0])
        m.beam(d * 0.06, d * (radius - 0.06), 0.045, 0.045)
    q = m.mark()
    m.lathe([(0.10, -0.12), (0.12, -0.05), (0.12, 0.05), (0.10, 0.12)], PLANKS, 10, wrap=0.7)
    m.move(q, turn((1, 0, 0), math.pi / 2))
    m.move(start, None, at)


@piece("campfire", variants=1, fire=(0, 0.22, 0))
def campfire(m):
    r = m.rng
    for i in range(11):
        a = i / 11 * 2 * math.pi
        s = r.uniform(0.2, 0.3)
        m.stone((0.62 * math.cos(a), s * 0.28, 0.62 * math.sin(a)), (s * 1.1, s * 0.85, s))
    coals(m, (0, 0.03, 0), 0.42, 34)
    burning_logs(m, (0, 0.08, 0), 0.5, 7)


@piece("tent", variants=1)
def tent(m):
    """A pilgrim's ridge tent, 2.6 m deep, open to the front."""
    for z in (-1.3, 1.3):
        for s in (-1, 1):
            m.beam((s * 1.12, 0, z), (s * -0.08, 2.05, z), 0.06, 0.06)
    m.beam((0, 1.92, -1.5), (0, 1.92, 1.5), 0.06, 0.06)
    nx, ny = 15, 11
    for s in (-1, 1):
        p, uv = [], []
        for j in range(ny):
            for i in range(nx):
                u, v = i / (nx - 1), j / (ny - 1)
                sag = 0.13 * math.sin(math.pi * v) * (0.6 + 0.4 * math.cos(u * 4 * math.pi))
                p.append((s * (1.32 * v + 0.02 - sag * 0.3), 1.96 - 1.88 * v - sag, (u - 0.5) * 2.9))
                uv.append((u * 2.9, v * 2.3))
        sheet(m, np.array(p), np.array(uv), nx, ny, CLOTH, np.array([0.62, 0.55, 0.45]))
    m.beam((-0.5, 0.06, -0.9), (-0.5, 0.06, 0.8), 0.6, 0.12, CLOTH, 0.05, tint=np.array([0.5, 0.42, 0.34]))


# ---- places


@piece("altar", variants=1, fire=(0, 1.32, 0))
def altar(m):
    """The altar of ash: a carved table on steps with bronze bands."""
    m.block((-1.9, 0, -1.15), (0.0, 0.17, 1.15), chip=0.2)
    m.block((0.0, 0, -1.15), (1.9, 0.17, 1.15), chip=0.2)
    m.block((-1.6, 0.17, -0.88), (1.6, 0.34, 0.88))
    m.block((-1.28, 0.34, -0.55), (1.28, 0.44, 0.55), rough=0.004)
    m.block((-1.18, 0.44, -0.46), (1.18, 1.02, 0.46), rough=0.003, chip=0)
    for s in (1, -1):
        for i in range(5):
            x = -0.92 + i * 0.46
            line = lancet(x, 0.76, 0.32, 5)
            pts = [(x - 0.16, 0.48), *line, (x + 0.16, 0.48)]
            m.sweep(np.column_stack([pts, np.full(len(pts), s * 0.47)]), [(-0.022, -0.02), (0.022, -0.02), (0.022, 0.035), (-0.022, 0.035)], (0, 0, s), BRONZE)
    for x in (-1.2, 1.2):
        for z in (-0.48, 0.48):
            shaft(m, (x, 0.44, z), 0.07, 0.62, 10, BRONZE)
    m.block((-1.42, 1.06, -0.64), (1.42, 1.22, 0.64), rough=0.004, bevel=0.035, chip=0.15)
    for z in (-0.65, 0.65):
        m.beam((-1.40, 1.14, z), (1.40, 1.14, z), 0.02, 0.05, BRONZE, 0.004)
    m.lathe([(0.10, 1.22), (0.22, 1.24), (0.12, 1.30), (0.30, 1.36), (0.50, 1.48), (0.52, 1.52), (0.46, 1.52), (0.40, 1.46), (0.02, 1.42)], BRONZE, 24, cap=False)
    coals(m, (0, 1.44, 0), 0.38, 26)


@piece("plinth", variants=1)
def plinth(m):
    """Foot for a statue, 1.3 m square, 1.1 m high."""
    for h, y0, y1 in ((0.72, 0, 0.22), (0.64, 0.22, 0.34)):
        m.block((-h, y0, -h), (h, y1, h), rough=0.005)
    m.block((-0.54, 0.34, -0.54), (0.54, 0.94, 0.54), rough=0.004, chip=0)
    for i in range(4):
        start = m.mark()
        line = lancet(0, 0.66, 0.62, 6)
        pts = [(-0.31, 0.40), *line, (0.31, 0.40)]
        m.sweep(np.column_stack([pts, np.full(len(pts), 0.55)]), [(-0.025, -0.02), (0.025, -0.02), (0.025, 0.03), (-0.025, 0.03)], (0, 0, 1))
        m.move(start, turn(UP, i * math.pi / 2))
    m.block((-0.62, 0.94, -0.62), (0.62, 1.10, 0.62), rough=0.005)


@piece("well", variants=1)
def well(m):
    """A healing well: round basin with bronze lip under a small iron arch."""
    for y0, y1, r1 in ((0.0, 0.34, 1.02), (0.34, 0.66, 0.96)):
        n = 12
        for i in range(n):
            off = 0.5 if y0 else 0
            a, b = (i + off + 0.012) / n * 2 * math.pi, (i + off + 0.988) / n * 2 * math.pi
            m.hexa([((r1 if q[0] > 0 else 0.62) * math.cos(b if q[2] > 0 else a), y1 if q[1] > 0 else y0, (r1 if q[0] > 0 else 0.62) * math.sin(b if q[2] > 0 else a)) for q in CORNERS], rough=0.006, chip=0.12)
    m.lathe([(1.06, 0.66), (1.08, 0.70), (1.08, 0.78), (1.02, 0.81), (0.62, 0.81), (0.60, 0.77), (0.60, 0.40)], ASHLAR, 28, cap=False)
    for s in (-1, 1):
        m.rod([(s * 0.86, 0.8, 0), (s * 0.86, 1.75, 0), (s * 0.62, 2.12, 0), (0, 2.36, 0)], [0.035, 0.03, 0.028, 0.03], IRON, 6)
    m.rod([(0, 2.36, 0), (0, 2.75, 0)], [0.03, 0.004], IRON, 5)
    m.rod([(-0.14, 2.52, 0), (0.14, 2.52, 0)], 0.014, IRON, 5)
    lantern(m, (0, 1.62, 0))


@piece("chest", variants=1)
def chest(m):
    """Reliquary coffer, closed."""
    m.block((-0.62, 0, -0.40), (0.62, 0.10, 0.40), mat=IRON, rough=0.002, chip=0)
    for i in range(4):
        m.beam((-0.56, 0.17 + i * 0.125, 0.345), (0.56, 0.17 + i * 0.125, 0.345), 0.05, 0.12)
        m.beam((-0.56, 0.17 + i * 0.125, -0.345), (0.56, 0.17 + i * 0.125, -0.345), 0.05, 0.12)
        for s in (-1, 1):
            m.beam((s * 0.555, 0.17 + i * 0.125, -0.32), (s * 0.555, 0.17 + i * 0.125, 0.32), 0.05, 0.12)
    prof = [(0.36 * math.cos(t), 0.62 + 0.26 * math.sin(t)) for t in np.linspace(0, math.pi, 9)]
    for i in range(8):
        a, b = prof[i], prof[i + 1]
        mid = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        m.beam((-0.57, mid[1], mid[0]), (0.57, mid[1], mid[0]), math.dist(a, b) * 0.96, 0.04, roll=math.atan2(b[1] - a[1], b[0] - a[0]))
    for x in (-0.57, 0.57):
        m.fan([(x, y, z) for z, y in prof], (math.copysign(1, x), 0, 0), PLANKS, 0.8)
    for x in (-0.44, 0.0, 0.44):
        m.sweep([(x, y + 0.02 * math.sin(t), z * 1.06) for (z, y), t in zip(prof, np.linspace(0, math.pi, 9))], [(-0.045, -0.008), (0.045, -0.008), (0.045, 0.012), (-0.045, 0.012)], [(0, math.sin(t), math.cos(t)) for t in np.linspace(0, math.pi, 9)], BRONZE, uv=True)
        for s in (-1, 1):
            m.beam((x, 0.08, s * 0.378), (x, 0.62, s * 0.378), 0.09, 0.016, BRONZE, 0.003, roll=0 if False else math.pi / 2)
    m.block((-0.11, 0.48, 0.36), (0.11, 0.74, 0.42), mat=GOLD, rough=0.001, chip=0, bevel=0.02)
    m.lathe([(0.032, 0), (0.032, 0.02)], IRON, 8, centre=(0, 0.58, 0.41))


def build(name):
    """Meshes of a piece: one for each variant, named `name` or `name_1`, `name_2`."""
    make, meta = PIECES[name]
    count = meta.get("variants", 1)
    names = [name] if count == 1 else [f"{name}_{i + 1}" for i in range(count)]
    out = []
    for n in names:
        m = Mesh(n)
        make(m)
        out.append((n, m, {k: v for k, v in meta.items() if k != "variants"}))
    return out
