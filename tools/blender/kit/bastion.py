"""The pieces of the second chapter: a fortress of singers on a rock in a drowned valley.

What stands at the water reaches down to it, 5 m below the way. Bronze whose tint is
greener than red is overgrown with verdigris (kit.wgsl). Pieces of SHADE are never seen:
they are the roofs above the picture and throw their shadows into it.
"""

import math

import numpy as np

from arms import SOUL
from pieces import coping, courses, masonry, moulding_solid, opening, piece, shaft
from relics import GRID, STROKES
from shapes import (
    ASHLAR, BARK, BONE, BRONZE, CLOTH, GLOW, IRON, MARBLE, MASONRY, PLANKS, SHADE, SLATES, UP, WAX,
    CORNERS, lancet, noise1, turn, unit,
)
from worn import CANDLE, ring_path

FOOT = -5.4  # under the water beside a bridge
GREEN = np.array([0.62, 0.92, 0.84])  # old bronze
BRIGHT = np.array([1.0, 0.95, 0.80])  # where it broke
FLAME = np.array(CANDLE)


def ring_of(m, inner, outer, y0, y1, count, shift=0.0, start=0.0, end=360.0, **look):
    """A course of stones along a circle."""
    step = math.radians(end - start) / count
    for i in range(count):
        a, b = math.radians(start) + (i + shift + 0.012) * step, math.radians(start) + (i + shift + 0.988) * step
        m.hexa([((outer if q[0] > 0 else inner) * math.cos(b if q[2] > 0 else a), y1 if q[1] > 0 else y0, (outer if q[0] > 0 else inner) * math.sin(b if q[2] > 0 else a)) for q in CORNERS], **look)


def panel(m, corners, mat, tint):
    """A flat piece between four corners, seen from the side of its normal."""
    p = np.array(corners, float)
    n = unit(np.cross(p[1] - p[0], p[3] - p[0]))
    m.add(p, np.tile(n, (4, 1)), [(0, 1, 2), (0, 2, 3)], mat, tint)


# ---- bells


# Outline of a bell: distance from the axis and height, both in radii of the lip.
BELL = [(1.0, 0.0), (0.995, 0.05), (0.965, 0.10), (0.915, 0.17), (0.86, 0.26), (0.80, 0.38), (0.745, 0.52), (0.70, 0.68), (0.665, 0.86), (0.64, 1.04), (0.625, 1.20), (0.60, 1.31), (0.55, 1.39), (0.44, 1.45), (0.26, 1.49), (0.0, 1.50)]
WALLS = [0.085, 0.10, 0.095, 0.075, 0.06, 0.052, 0.047, 0.044, 0.042, 0.042, 0.045, 0.05, 0.055, 0.06, 0.06, 0.06]


def turned(m, profile, mat, sides=20, centre=(0, 0, 0), tint=1.0, hard=(), wrap=None):
    """Turned work whose points are shared: smooth, except at the profile's `hard` points."""
    cuts = [0, *hard, len(profile) - 1]
    seed = m.rng.random()
    a = np.arange(sides + 1) / sides * 2 * math.pi
    around = np.stack([np.cos(a), np.zeros(sides + 1), np.sin(a)], 1)
    for lo, hi in zip(cuts[:-1], cuts[1:]):
        q = np.array(profile[lo : hi + 1], float)
        step = np.gradient(q, axis=0)
        out = unit(np.column_stack([step[:, 1], -step[:, 0]]))
        p = around[None] * q[:, 0][:, None, None] + UP * q[:, 1][:, None, None] + np.asarray(centre, float)
        n = around[None] * out[:, 0][:, None, None] + UP * out[:, 1][:, None, None]
        k = sides + 1
        f = np.array([t for i in range(len(q) - 1) for j in range(sides) for t in ((i * k + j, (i + 1) * k + j, (i + 1) * k + j + 1), (i * k + j, (i + 1) * k + j + 1, i * k + j + 1))])
        p, n = p.reshape(-1, 3), n.reshape(-1, 3)
        # The widest face tells which way round they run.
        area = np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]])
        if (area * n[f[:, 0]]).sum() < 0:
            f = f[:, ::-1]
        uv = None
        if wrap:
            run = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(q, axis=0).T))])
            uv = np.stack(np.meshgrid(run, np.arange(k) / sides * wrap, indexing="ij"), 2).reshape(-1, 2)
        m.add(p, n, f, mat, tint, seed, uv)


def bell(m, radius, at=(0, 0, 0), sides=24, tint=GREEN, clapper=True, loops=True):
    """A whole bell, its lip at `at`."""
    start = m.mark()
    outer = []
    for (r, y), (r2, y2) in zip(BELL, BELL[1:]):
        outer.append((r, y))
        if y in (0.10, 0.52, 1.04) and sides > 12:
            outer += [(r + (r2 - r) * t + b, y + (y2 - y) * t) for t, b in ((0.15, 0.0), (0.22, 0.02), (0.34, 0.02), (0.42, 0.0))]
    outer.append(BELL[-1])
    inner = [(max(r - w, 0.0), max(y - (0.0 if r > 0.5 else w), 0.0)) for (r, y), w in zip(BELL, WALLS)][:: 2 if sides > 12 else 4]
    profile = [(r * radius, y * radius) for r, y in inner[::-1] + outer]
    k = len(inner) - 1
    turned(m, profile[: k + 1], BRONZE, sides, tint=np.asarray(tint) * 0.6)
    turned(m, profile[k:], BRONZE, sides, tint=tint, hard=(1,))
    if loops:
        for i in range(4):
            a = i * math.pi / 2 + 0.4
            d = np.array([math.cos(a), 0, math.sin(a)])
            m.rod(np.array([d * 0.22 + UP * 1.46, d * 0.27 + UP * 1.64, UP * 1.80]) * radius, 0.055 * radius, BRONZE, 5, tint, cap=False)
    if clapper:
        m.rod(np.array([UP * 1.30, UP * 0.30, UP * 0.16, UP * 0.02, UP * -0.10]) * radius + (0.02, 0, 0.02), np.array([0.03, 0.035, 0.11, 0.12, 0.03]) * radius, IRON, 7)
    m.move(start, None, at)


def shell(m, radius, first, last, rows=30, columns=30, tint=GREEN, high=None):
    """A part of a great bell: from the angle `first(y)` to the angle `last(y)`, degrees from the
    right towards the front. The edges are fresh breaks. `high` cuts it off below the crown."""
    top = high or BELL[-1][1]
    ys = np.array([q[1] for q in BELL])
    rs = np.array([q[0] for q in BELL])
    ws = np.array(WALLS)
    # Rows sit close where the outline bends.
    way = np.concatenate([[0], np.cumsum(np.hypot(np.diff(rs), np.diff(ys)))])
    at = np.linspace(0, np.interp(top, ys, way), rows)
    y = np.interp(at, way, ys)
    r = np.interp(at, way, rs)
    w = np.interp(at, way, ws)
    band = 0.012 * (np.exp(-(((y - 0.13) / 0.02) ** 2)) + np.exp(-(((y - 0.42) / 0.02) ** 2)) + np.exp(-(((y - 0.72) / 0.02) ** 2)) + np.exp(-(((y - 1.15) / 0.025) ** 2)))
    a0 = np.radians([first(v * radius) for v in y])
    a1 = np.radians([last(v * radius) for v in y])
    t = np.linspace(0, 1, columns)
    ang = a0[:, None] + (a1 - a0)[:, None] * t
    ring = np.stack([np.cos(ang), np.zeros_like(ang), np.sin(ang)], 2)
    outer = ring * (r + band)[:, None, None] + UP * y[:, None, None]
    slope = unit(np.column_stack([np.gradient(y), -np.gradient(r)]))
    normal = ring * slope[:, 0][:, None, None] + UP * slope[:, 1][:, None, None]
    inner = outer - normal * w[:, None, None]
    inner[0] = outer[0] - ring[0] * w[0]
    inner[..., 1] = np.maximum(inner[..., 1], 0.0)
    quads = np.array([(i * columns + j, i * columns + j + 1, (i + 1) * columns + j + 1, (i + 1) * columns + j) for i in range(rows - 1) for j in range(columns - 1)])
    faces = np.concatenate([quads[:, [0, 1, 2]], quads[:, [0, 2, 3]]])

    def skin(p, n, tone):
        f = faces
        q = p.reshape(-1, 3)
        mid = len(f) // 4
        if np.dot(np.cross(q[f[mid][1]] - q[f[mid][0]], q[f[mid][2]] - q[f[mid][0]]), n.reshape(-1, 3)[f[mid][0]]) < 0:
            f = f[:, ::-1]
        m.add(q * radius, n.reshape(-1, 3), f, BRONZE, tone)

    skin(outer, normal, tint)
    skin(inner, -normal, np.asarray(tint) * 0.62)

    def seam(a, b, out, tone):
        k = len(a)
        p = np.stack([a, b], 1).reshape(-1, 3) * radius
        f = np.array([t for i in range(k - 1) for t in ((2 * i, 2 * i + 1, 2 * i + 3), (2 * i, 2 * i + 3, 2 * i + 2))])
        mid = f[len(f) // 2]
        if np.dot(np.cross(p[mid[1]] - p[mid[0]], p[mid[2]] - p[mid[0]]), out[len(out) // 2]) < 0:
            f = f[:, ::-1]
        m.add(p, np.repeat(out, 2, 0), f, BRONZE, tone)

    side = np.stack([-np.sin(ang), np.zeros_like(ang), np.cos(ang)], 2)
    seam(outer[:, 0], inner[:, 0], -side[:, 0], BRIGHT)
    seam(outer[:, -1], inner[:, -1], side[:, -1], BRIGHT)
    seam(outer[0], inner[0], np.tile(-UP, (columns, 1)), tint)
    if high:
        seam(outer[-1], inner[-1], np.tile(UP, (columns, 1)), BRIGHT)


def letter(m, size, z, tint):
    """A sign of raised strokes that looks to the front."""
    r = m.rng
    for k in r.choice(len(STROKES), r.integers(3, 6), replace=False):
        a, b = (np.array([(GRID[i][0] / 2 - 0.5) * 0.62, GRID[i][1] / 3 - 0.5]) * size for i in STROKES[k])
        along = unit(b - a) * size * 0.05
        side = np.array([-along[1], along[0]]) * 1.3
        p = np.array([(*q, z) for q in (a - along - side, b + along - side, b + along + side, a - along + side)])
        m.add(p, unit(np.array([(0, 0, 1)] * 4) + (p - p.mean(0)) / size * 1.5), [(0, 1, 2), (0, 2, 3)], BRONZE, tint)


def script(m, radius, y, size, first, last, count, tint):
    """Letters nobody can read around a bell of this radius."""
    r = np.interp(y / radius, [q[1] for q in BELL], [q[0] for q in BELL]) * radius
    lean = math.atan2(np.interp((y + 0.3) / radius, [q[1] for q in BELL], [q[0] for q in BELL]) * radius - r, 0.3)
    for i in range(count):
        a = math.radians(first + (last - first) * (i + 0.5) / count)
        start = m.mark()
        letter(m, size, 0.018, tint)
        m.move(start, turn(UP, math.pi / 2 - a) @ turn((1, 0, 0), lean), np.array([math.cos(a) * r, y, math.sin(a) * r]))


def crack(m, foot, top, width, wander, close=0.4):
    """Half-width in metres of a break at a height: wide at the foot, a hair at the top."""
    line = noise1(m.rng, 40, 4) * wander
    rough = noise1(m.rng, 40, 4) * wander * 0.6
    ys = np.linspace(0, top, 40)

    def at(y):
        t = min(max((y - foot) / (top - foot), 0.0), 1.0)
        half = width / 2 * (1 - t**1.8) + close * 0.05
        return float(np.interp(y, ys, line)) * min(1.0, y / top + 0.25), half + float(np.interp(y, ys, rough)) * (1 - t)

    return at


@piece("bell_gate", variants=1)
def bell_gate(m):
    """The great bell of the gate, 8 m across: it stands where it fell, and one walks through its crack."""
    radius = 4.0
    front, back = crack(m, 1.6, 5.3, 2.9, 0.35), crack(m, 1.4, 4.8, 2.9, 0.30)
    reach = lambda y: np.interp(y / radius, [q[1] for q in BELL], [q[0] for q in BELL]) * radius + 0.05

    def edge(split, middle, side):
        def at(y):
            shift, half = split(y)
            return middle + math.degrees(math.asin(min(max((shift + side * half) / max(reach(y), 0.6), -0.95), 0.95)))
        return at

    # Angles run from the right over the front: 90 is the front, 270 the back.
    shell(m, radius, edge(back, -92, 1), edge(front, 90, -1), 27, 26)
    shell(m, radius, edge(front, 90, 1), edge(back, 268, -1), 27, 26)
    script(m, radius, 2.05, 0.42, -62, 62, 15, GREEN * 1.35)
    script(m, radius, 2.05, 0.42, 118, 242, 15, GREEN * 1.35)
    script(m, radius, 4.72, 0.30, -80, 78, 22, GREEN * 1.35)
    script(m, radius, 4.72, 0.30, 100, 258, 22, GREEN * 1.35)
    for i in range(6):
        a = i / 6 * 2 * math.pi + 0.3
        d = np.array([math.cos(a), 0, math.sin(a)])
        m.rod([d * 1.0 + UP * 5.95, d * 1.12 + UP * 6.5, d * 0.7 + UP * 7.1, d * 0.1 + UP * 7.2], 0.17, BRONZE, 7, GREEN)
    # The tongue lies where it dropped.
    start = m.mark()
    m.rod([(0, 0, -1.7), (0, 0, 1.2)], [0.10, 0.13], IRON, 8, 0.8)
    m.rod([(0, 0, 0.9), (0, 0, 1.25), (0, 0, 1.6), (0, 0, 1.95), (0, 0, 2.15)], [0.16, 0.38, 0.46, 0.34, 0.10], IRON, 12, 0.8)
    m.move(start, turn(UP, 0.32) @ turn((1, 0, 0), 0.08), (-2.35, 0.42, -0.2))
    m.move(0, turn((0, 0, 1), math.radians(4.0)) @ turn((1, 0, 0), math.radians(-2.5)), (0, -0.22, 0))


@piece("bell_shard", variants=1)
def bell_shard(m):
    """What broke out of a great bell, lying on its face."""
    left, right = noise1(m.rng, 24, 4) * 5, noise1(m.rng, 24, 4) * 5
    ys = np.linspace(0, 3.2, 24)
    shell(m, 4.0, lambda y: 74 + float(np.interp(y, ys, left)) + y * 2.6, lambda y: 106 + float(np.interp(y, ys, right)) - y * 3.0, 14, 12, high=0.76)
    m.move(0, None, (0, 0, -3.6))
    m.move(0, turn((1, 0, 0), math.radians(80)), (0, 0.30, -1.3))


@piece("bell_great", variants=1, opens=True)
def bell_great(m):
    """The great bell of the court on its side, 7 m across; its mouth looks to the front."""
    radius = 3.5
    split = crack(m, 0.4, 3.9, 1.1, 0.5)
    reach = lambda y: np.interp(y / radius, [q[1] for q in BELL], [q[0] for q in BELL]) * radius + 0.05

    def edge(side):
        def at(y):
            shift, half = split(y)
            return 40 + math.degrees(math.asin(min(max((shift + side * half) / max(reach(y), 0.6), -0.95), 0.95)))
        return at

    after, before = edge(1), edge(-1)
    shell(m, radius, after, lambda y: before(y) + 360, 27, 46)
    script(m, radius, 1.85, 0.40, 60, 380, 38, GREEN * 1.35)
    script(m, radius, 4.12, 0.28, 60, 380, 44, GREEN * 1.35)
    for i in range(6):
        a = i / 6 * 2 * math.pi + 0.3
        d = np.array([math.cos(a), 0, math.sin(a)])
        m.rod([d * 0.9 + UP * 5.2, d * 1.0 + UP * 5.7, d * 0.6 + UP * 6.2, d * 0.1 + UP * 6.3], 0.15, BRONZE, 7, GREEN)
    m.rod([(0, 5.0, 0), (0.3, 1.4, 0.2)], [0.10, 0.14], IRON, 8, 0.8)
    m.rod([(0.33, 1.5, 0.2), (0.36, 1.1, 0.22), (0.38, 0.7, 0.24), (0.40, 0.3, 0.25), (0.41, 0.15, 0.25)], [0.16, 0.36, 0.42, 0.30, 0.08], IRON, 12, 0.8)
    # The mouth looks to the front and a little up: the bell rests on lip and shoulder.
    m.move(0, turn((1, 0, 0), math.radians(-106)), (0, 3.0, 2.9))


def frame(m, wide, high, depth=1.1):
    """A gallows of oak for a bell."""
    for s in (-1, 1):
        m.beam((s * wide / 2, 0, 0), (s * wide / 2, high, 0), 0.17, 0.17)
        m.beam((s * wide / 2, 0.09, -depth / 2), (s * wide / 2, 0.09, depth / 2), 0.17, 0.18)
        for z in (-1, 1):
            m.beam((s * wide / 2, 0.16, z * depth * 0.45), (s * wide / 2, high * 0.55, 0), 0.10, 0.11)
    m.beam((-wide / 2 - 0.28, high + 0.09, 0), (wide / 2 + 0.28, high + 0.09, 0), 0.19, 0.20)
    for s in (-1, 1):
        m.beam((s * wide / 2, high * 0.70, 0), (s * (wide / 2 - 0.42), high, 0), 0.09, 0.10)


@piece("bell_frame", variants=2)
def bell_frame(m):
    """A bell in its gallows; the second has fallen through."""
    if m.name[-1] == "1":
        frame(m, 1.9, 2.35)
        bell(m, 0.66, (0, 1.06, 0), 26)
        m.rod([(0, 2.44, 0), (0, 2.18, 0)], 0.05, IRON, 6)
    else:
        frame(m, 1.9, 2.35)
        m.move(0, turn((0, 0, 1), 0.05) @ turn((1, 0, 0), 0.06))
        start = m.mark()
        bell(m, 0.66, (0, 0, 0), 26)
        m.move(start, turn(UP, 0.7) @ turn((1, 0, 0), math.radians(-106)), (0.35, 0.58, 0.75))


def hung(m, at, size, drop=0.25):
    """A small bell on a short chain."""
    at = np.asarray(at, float)
    m.rod([at, at - UP * drop], 0.012, IRON, 4)
    bell(m, size, at - UP * (drop + size * 1.78), 9, clapper=False, loops=False)


@piece("bell_fallen", variants=2)
def bell_fallen(m):
    """A bell of the height of a hip on the ground; the second lies on its side."""
    if m.name[-1] == "1":
        bell(m, 0.74, (0, 0, 0), 26, clapper=False)
        m.move(0, turn((0, 0, 1), 0.16) @ turn((1, 0, 0), -0.10), (0, -0.06, 0))
    else:
        bell(m, 0.60, (0, 0, 0), 24)
        m.move(0, turn((1, 0, 0), math.radians(-106)), (0, 0.52, 0.45))


@piece("bell_line", variants=2)
def bell_line(m):
    """Small bells and rags on a rope between two posts, one for everybody somebody prays for.
    The second spans a way, high enough to walk through."""
    r = m.rng
    high, half, many = ((2.75, 2.1, 6), (3.8, 3.3, 9))[int(m.name[-1]) - 1]
    for s in (-1, 1):
        m.beam((s * half, 0, 0), (s * (half + 0.12), high + 0.15, r.uniform(-0.08, 0.08)), 0.13, 0.13, BARK)
        for _ in range(5):
            a, k = r.uniform(0, 6.3), r.uniform(0.10, 0.19)
            m.stone((s * half + math.cos(a) * 0.22, k * 0.35, math.sin(a) * 0.22), (k * 1.6, k, k * 1.3))
    sag = lambda t: np.array([-half + 2 * half * t, high - 0.42 * 4 * t * (1 - t), 0.0])
    m.rod([sag(t) for t in np.linspace(0, 1, 13)], 0.016, CLOTH, 4, 0.5, cap=False)
    for i in range(many):
        t = (i + r.uniform(0.25, 0.75)) / many
        hung(m, sag(t), r.uniform(0.085, 0.15), r.uniform(0.06, 0.30))
    for i in range(many + 2):
        at = sag((i + r.uniform(0.0, 1.0)) / (many + 2))
        long, wide, lean = r.uniform(0.25, 0.62), r.uniform(0.05, 0.10), r.uniform(-0.12, 0.12)
        q = np.array([at + (-wide / 2, 0, 0.01), at + (wide / 2, 0, 0.01), at + (wide / 2 + lean, -long, 0.05), at + (-wide / 2 + lean, -long * 0.86, 0.05)])
        tint = np.array([(0.95, 0.90, 0.78), (0.62, 0.20, 0.16), (0.40, 0.55, 0.58)][r.integers(3)])
        m.add(q, np.tile([0.0, 0.0, 1.0], (4, 1)), [(0, 2, 1), (0, 3, 2)], CLOTH, tint)
        m.add(q, np.tile([0.0, 0.0, -1.0], (4, 1)), [(0, 1, 2), (0, 2, 3)], CLOTH, tint)


@piece("bell_wheel", variants=2)
def bell_wheel(m):
    """The wheel of a bell, 2.3 m across, with its headstock: against a wall; flat on the ground."""
    r = m.rng
    wide, many = 1.12, 14
    rim = [np.array([math.cos(i / many * 2 * math.pi), math.sin(i / many * 2 * math.pi), 0]) * wide for i in range(many + 1)]
    gone = 0 if m.name[-1] == "1" else 3
    for a, b in zip(rim[gone:], rim[gone + 1 :]):
        m.beam(a, b * 1.0, 0.075, 0.15)
    for i in range(6):
        d = np.array([math.cos(i * math.pi / 3 + 0.2), math.sin(i * math.pi / 3 + 0.2), 0])
        if gone and i == 0:
            m.beam(d * 0.1, d * 0.6, 0.07, 0.07)
        else:
            m.beam(d * 0.1, d * (wide - 0.02), 0.07, 0.07)
    m.beam((0, 0, -0.42), (0, 0, 0.42), 0.26, 0.26)
    m.rod([(0, 0, -0.56), (0, 0, 0.56)], 0.05, IRON, 7)
    if m.name[-1] == "1":
        m.move(0, turn((1, 0, 0), -0.32) @ turn((0, 0, 1), 0.5), (0, wide * 0.95, 0.62))
    else:
        m.move(0, turn(UP, r.uniform(0, 6)) @ turn((1, 0, 0), math.pi / 2 - 0.10), (0, 0.24, 0))


@piece("bell_crater", variants=2, soft=True)
def bell_crater(m):
    """Paving that a falling bell broke: plates heaved up around it, and cracks that run away from it."""
    r = m.rng
    for i in range(12):
        heading = i / 12 * 2 * math.pi + r.uniform(-0.22, 0.22)
        at = np.array([math.cos(heading), 0, math.sin(heading)]) * 3.3
        steps = r.integers(5, 10)
        left, right = [], []
        for k in range(steps + 1):
            d = np.array([math.cos(heading), 0, math.sin(heading)])
            side = np.array([-d[2], 0, d[0]]) * (0.13 * (1 - k / steps) ** 0.7 * r.uniform(0.6, 1.3) + 0.008)
            left.append(at - side)
            right.append(at + side)
            at = at + d * r.uniform(0.45, 0.8)
            heading += r.uniform(-0.5, 0.5)
        n = steps + 1
        p = np.array(left + right) + UP * 0.012
        f = [t for k in range(steps) for t in ((k, k + 1, n + k + 1), (k, n + k + 1, n + k))]
        if np.cross(p[f[0][1]] - p[f[0][0]], p[f[0][2]] - p[f[0][0]])[1] < 0:
            f = [t[::-1] for t in f]
        m.add(p, np.tile(UP, (2 * n, 1)), f, MASONRY, 0.10)
    for far, count, lift in ((3.7, 14, 0.42), (4.65, 17, 0.24), (5.5, 12, 0.10)):
        for k in range(count):
            if r.random() < 0.16:
                continue
            a = (k + r.uniform(-0.15, 0.15)) / count * 2 * math.pi
            wide, deep = 2 * math.pi * far / count * r.uniform(0.62, 0.92), r.uniform(0.6, 1.0)
            start = m.mark()
            torn = {(x, z): r.uniform(-0.22, 0.10, 2) for x in (-1, 1) for z in (-1, 1)}
            m.hexa([(q[0] * (wide / 2 + torn[q[0], q[2]][0]), -0.12 if q[1] < 0 else 0.0, q[2] * (deep / 2 + torn[q[0], q[2]][1])) for q in CORNERS], chip=0.45, bevel=0.02, rough=0.012)
            slope = lift * r.uniform(0.35, 1.0)
            m.move(start, turn(UP, math.pi / 2 - a + r.uniform(-0.25, 0.25)) @ turn((1, 0, 0), -slope) @ turn((0, 0, 1), r.uniform(-0.12, 0.12)), np.array([math.cos(a) * far, 0.05 + math.sin(slope) * deep / 2, math.sin(a) * far]))
    for _ in range(26):
        a, far, k = r.uniform(0, 6.3), r.uniform(3.1, 6.6), r.uniform(0.05, 0.17)
        m.stone((math.cos(a) * far, k * 0.3, math.sin(a) * far), (k * 1.5, k, k * 1.2))


@piece("bell_wall", variants=2)
def bell_wall(m):
    """A wall in whose window a bell hangs."""
    hole = (0.0, 0.75, 2.55, 2.0, 0.85)
    masonry(m, 4.0, 4.7, openings=[hole])
    opening(m, *hole, tracery=False)
    coping(m, -2, 2, 4.7)
    m.beam((-1.05, 3.18, 0), (1.05, 3.18, 0), 0.16, 0.18)
    if m.name[-1] == "1":
        bell(m, 0.66, (0, 1.95, 0), 24)
    else:
        for x, s, y in ((-0.48, 0.34, 2.36), (0.42, 0.42, 2.16)):
            bell(m, s, (x, y, 0), 16)


# ---- the edge of a bridge or a quay: its way ends at z = 0.3, the lake begins at z = 1.8


def flank(m, whole=1.0):
    """The side of a bridge down into the water: a blind arch between two piers under a ledge."""
    r = m.rng
    high = -FOOT - 0.36
    hole = (0.5, 0.0, 2.35, 3.0, 0.8)
    start = m.mark()
    masonry(m, 4.0, high, thick=0.34, openings=[hole], plinth=False, through=True)
    opening(m, *hole, thick=0.46, tracery=False, hood=False)
    m.move(start, None, (0, FOOT, 1.40))
    panel(m, [(-1.1, FOOT, 1.30), (2.0, FOOT, 1.30), (2.0, -0.3, 1.30), (-1.1, -0.3, 1.30)], MASONRY, 0.30)
    # The pier: a sharp nose against the water, set back twice.
    for y0, y1 in courses(r, high, 0.56, 0.50, 0.62):
        out = 2.55 if y0 < 1.7 else 2.10 if y0 < 3.4 else 1.80
        m.block((-2.0, FOOT + y0, 1.1), (-1.0, FOOT + y1, out), tilt=0.004)
    for y, a, b in ((1.7, 2.10, 2.55), (3.4, 1.80, 2.10)):
        slope = [(a - 0.02, 0.0), (a - 0.02, (b - a) * 1.3), (b + 0.05, 0.08), (b + 0.05, 0.0)]
        moulding_solid(m, [[(x, FOOT + y + v, z) for z, v in slope] for x in (-2.04, -0.96)])
    for i in range(5):
        x = -0.55 + i * 0.6
        m.hexa([(x + (0.11 if u > 0 else -0.11), -0.20 if v > 0 else (-0.42 if w > 0 else -0.62), 1.86 if w > 0 else 1.45) for u, v, w in CORNERS], rough=0.004)
    x = -2.0
    while x < 1.95:
        w = r.uniform(0.9, 1.35)
        if 2.0 - x - w < 0.5:
            w = 2.0 - x
        if r.random() < whole:
            m.block((x + 0.01, -0.22, 0.45), (x + w - 0.01, 0.07, r.uniform(1.93, 2.0)), tilt=0.008, chip=0.2, bevel=0.035)
        else:
            m.block((x + 0.01, -0.22, 0.45), (x + w - 0.01, 0.05, r.uniform(1.0, 1.5)), tilt=0.03, chip=0.7, rough=0.03)
        x += w


@piece("quay", variants=2)
def quay(m):
    """A parapet as high as a hip on the side of a bridge."""
    flank(m)
    start = m.mark()
    masonry(m, 4.0, 0.80, thick=0.44, through=True)
    coping(m, -2.0, 2.0, 0.80, 0.44, 0.07)
    m.move(start, None, (0, 0, 0.62))


def chain(m, a, b, sag, links, thick=0.030):
    """Links seen from the side and from above by turns."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    t = np.linspace(0, 1, links + 1)
    line = a + (b - a) * t[:, None] - UP * (sag * 4 * t * (1 - t))[:, None]
    for i in range(links):
        d = line[i + 1] - line[i]
        along = unit(d)
        side = unit(np.cross(along, UP))
        lift = np.cross(side, along)
        w, h = (thick * 1.5, thick * 0.55) if i % 2 else (thick * 0.55, thick * 1.5)
        loop = np.array([side * w, lift * h, -side * w, -lift * h])
        m.tube(np.array([line[i] - d * 0.15 + loop, line[i + 1] + d * 0.15 + loop]), IRON, 1.0, False)
    return line


@piece("quay_chain", variants=1)
def quay_chain(m):
    """Chains with small bells between posts on the side of a bridge."""
    flank(m)
    m.block((-1.98, 0.0, 0.40), (-1.52, 0.24, 0.86))
    m.block((-1.92, 0.24, 0.46), (-1.58, 0.98, 0.80), rough=0.006)
    m.block((-1.97, 0.98, 0.41), (-1.53, 1.12, 0.85))
    turned(m, [(0.05, 1.12), (0.11, 1.18), (0.13, 1.26), (0.09, 1.35), (0.0, 1.39)], ASHLAR, 10, (-1.75, 0, 0.63), m.tone())
    deep = m.rng.uniform(0.28, 0.42)
    line = chain(m, (-1.58, 0.92, 0.63), (2.08, 0.92, 0.63), deep, 27)
    chain(m, (-1.58, 0.50, 0.63), (2.08, 0.50, 0.63), 0.20, 27)
    for i, s in ((5, 0.085), (12, 0.105), (20, 0.080)):
        hung(m, line[i], s, 0.03)


@piece("quay_torn", variants=2)
def quay_torn(m):
    """A side whose parapet went down into the lake."""
    r = m.rng
    flank(m, 0.45)
    start = m.mark()
    line = np.interp(np.linspace(-2, 2, 33), [-2, -1.5, -1.0, 0.9, 1.6, 2], [0.75, 0.5, 0.05, 0.0, 0.25, 0.55]) + noise1(r, 33, 3) * 0.12
    masonry(m, 4.0, 0.80, thick=0.44, through=True, top=lambda x: float(np.interp(x, np.linspace(-2, 2, 33), line)))
    m.move(start, None, (0, 0, 0.62))
    for _ in range(5):
        k = r.uniform(0.12, 0.26)
        m.stone((r.uniform(-1.6, 1.6), k * 0.3, r.uniform(0.2, 1.4)), (k * 1.4, k * 0.8, k))


@piece("span_torn", variants=2)
def span_torn(m):
    """Where a bridge broke off: courses that end in the air, the hollow of a vault below. Its face looks to +z."""
    r = m.rng
    y = 0.03
    for row in range(10):
        h = [0.24, 0.30][min(row, 1)] if row < 2 else r.uniform(0.42, 0.52)
        x = -2.0 - r.uniform(0, 0.4)
        while x < 2.0:
            w = r.uniform(0.55, 1.05)
            out = r.uniform(0.75, 1.60) if row < 3 else r.uniform(0.95, 1.45) + 0.05 * row
            back = -0.35 if row == 0 else 0.35
            if r.random() > (0.12 if row < 5 else 0.05):
                m.block((x + 0.01, y - h, back), (min(x + w, 2.1) - 0.01, y, out), tilt=0.03 if row < 3 else 0.015, chip=0.5, rough=0.025, tint=m.tone() * (0.95 if row < 2 else 0.8))
            x += w
        y -= h
    for _ in range(9):
        k = r.uniform(0.12, 0.3)
        m.stone((r.uniform(-1.8, 1.8), r.uniform(-1.2, 0.02), r.uniform(0.9, 1.5)), (k * 1.3, k * 0.8, k))
    panel(m, [(-2.2, FOOT, 0.92), (2.2, FOOT, 0.92), (2.2, y + 0.2, 0.92), (-2.2, y + 0.2, 0.92)], MASONRY, 0.30)


def octagon(radius, y, turn_=math.pi / 8):
    a = -np.arange(8) / 8 * 2 * math.pi + turn_
    k = radius / math.cos(math.pi / 8)
    return np.column_stack([np.cos(a) * k, np.full(8, y), np.sin(a) * k])


@piece("belfry", variants=2)
def belfry(m):
    """A turret on a pier of its own: under its stone helmet hangs a bell. The second has lost its helmet."""
    whole = m.name[-1] == "1"
    loops, joints, y = [], [], FOOT
    out = lambda y: 1.42 - 0.10 * (y > -3.6) - 0.12 * (y > -1.4) + 0.07 * max(0.0, -3.6 - y)
    while y < -0.5:
        step = 0.52
        loops += [octagon(out(y) - 0.02, y), octagon(out(y), y + 0.025), octagon(out(y), y + step - 0.025), octagon(out(y) - 0.02, y + step)]
        joints += [len(loops) - 4, len(loops) - 1]
        y += step
    m.rings(loops, joints=joints, cap=False)
    m.rings([octagon(1.20, y), octagon(1.46, y + 0.16), octagon(1.46, y + 0.32), octagon(1.30, y + 0.40)])
    base = y + 0.40
    for k, (y0, y1) in enumerate(((base, 0.42), (0.42, 0.86))):
        ring_of(m, 0.62, 1.16, y0, y1, 8, 0.5 * (k % 2), rough=0.006)
    ring_of(m, 0.55, 1.26, 0.86, 1.02, 8, 0.5, rough=0.006)
    m.fan(octagon(0.9, 0.90), UP, ASHLAR, 0.5)
    for i in range(4):
        a = i * math.pi / 2 + math.pi / 4
        at = (0.90 * math.cos(a), 1.02, 0.90 * math.sin(a))
        tall = 1.75 if whole or i in (1, 2) else [0.55, 0, 0, 0.9][i]
        if tall == 1.75:
            turned(m, [(0.19, 0), (0.19, 0.10), (0.13, 0.17), (0.12, 0.20), (0.12, 1.47), (0.15, 1.50), (0.14, 1.55), (0.21, 1.69), (0.21, 1.75)], ASHLAR, 9, at, m.tone(), hard=(1, 7))
        else:
            turned(m, [(0.19, 0), (0.19, 0.10), (0.13, 0.17), (0.12, 0.20), (0.12, tall), (0.0, tall + 0.08)], ASHLAR, 9, at, m.tone(), hard=(1, 4))
    if whole:
        for i in range(4):
            start = m.mark()
            line = lancet(0, 0.0, 1.06, 6, 0.9)
            top = line[:, 1].max() + 0.20
            for s in (-1, 1):
                face = np.array([(x, y, s * 0.15) for x, y in line] + [(x * 1.32, top, s * 0.15) for x in line[:, 0]])
                k = len(line)
                f = np.array([t for j in range(k - 1) for t in ((j, j + 1, k + j + 1), (j, k + j + 1, k + j))])
                if np.dot(np.cross(face[f[0][1]] - face[f[0][0]], face[f[0][2]] - face[f[0][0]]), (0, 0, s)) < 0:
                    f = f[:, ::-1]
                m.add(face, np.tile((0, 0, s), (2 * k, 1)), f, ASHLAR, m.tone(0.05))
            m.sweep(np.column_stack([line, np.zeros(len(line))]), [(-0.16, -0.05), (0.16, -0.05), (0.16, 0.03), (-0.16, 0.03)], np.column_stack([-np.gradient(line[:, 1]), np.gradient(line[:, 0]), np.zeros(len(line))]), cap=False)
            m.move(start, turn(UP, i * math.pi / 2), np.array([math.sin(i * math.pi / 2) * 0.72, 2.77, math.cos(i * math.pi / 2) * 0.72]))
        crown = 3.77
        m.rings([octagon(1.02, crown - 0.06), octagon(1.08, crown + 0.02), octagon(1.08, crown + 0.10), octagon(0.90, crown + 0.20), octagon(0.10, crown + 2.0), octagon(0.10, crown + 2.05)])
        turned(m, [(0.05, crown + 2.0), (0.14, crown + 2.12), (0.06, crown + 2.24), (0.10, crown + 2.32), (0.0, crown + 2.5)], ASHLAR, 8, tint=1.0)
        m.beam((-0.85, 2.72, 0), (0.85, 2.72, 0), 0.12, 0.13)
        bell(m, 0.52, (0, 1.62, 0), 18)
    else:
        m.beam((-0.95, 2.70, -0.62), (0.75, 2.86, -0.66), 0.12, 0.13)
        start = m.mark()
        bell(m, 0.42, (0, 0, 0), 18)
        m.move(start, turn((0, 0, 1), 0.5) @ turn((1, 0, 0), -0.4), (0.12, 1.02, 0.10))
        for _ in range(7):
            k = m.rng.uniform(0.15, 0.34)
            a = m.rng.uniform(0, 6.3)
            m.stone((math.cos(a) * 0.95, 1.06, math.sin(a) * 0.95), (k * 1.2, k * 0.8, k))


# ---- the gate


@piece("gate_tower", variants=1)
def gate_tower(m):
    """A round tower, 9 m high. On its right side springs the arch that the bell broke through."""
    r = m.rng
    y, high = 0.0, 7.7
    row = 0
    while y < high - 0.2:
        h = min(r.uniform(0.62, 0.76), high - y)
        out = 3.0 + max(0.0, 1.5 - y) * 0.26 + r.normal(0, 0.008)
        ring_of(m, out - 0.55, out, y, y + h, 15, 0.5 * (row % 2), rough=0.008, chip=0.12)
        y += h
        row += 1
    for a, low in ((90, 2.6), (90, 5.6), (150, 4.4), (30, 4.4), (270, 4.6)):
        t = math.radians(a)
        out = np.array([math.cos(t), 0, math.sin(t)])
        side = np.array([-out[2], 0, out[0]])
        q = [out * 3.10 + side * u * 0.11 + UP * (low + v) for u, v in ((-1, 0), (1, 0), (1, 1.15), (-1, 1.15))]
        if np.dot(np.cross(q[1] - q[0], q[3] - q[0]), out) < 0:
            q = q[::-1]
        panel(m, q, MASONRY, 0.10)
        for u in (-1, 1):
            m.hexa([out * (3.16 if z > 0 else 2.9) + side * (u * 0.21 + x * 0.10) + UP * (low - 0.05 + (1.25 if v > 0 else 0)) for x, v, z in CORNERS], rough=0.004)
    for i in range(20):
        t = (i + 0.5) / 20 * 2 * math.pi
        out, side = np.array([math.cos(t), 0, math.sin(t)]), np.array([-math.sin(t), 0, math.cos(t)])
        m.hexa([out * ((3.42 if v > 0 else 3.02) if z > 0 else 2.7) + side * x * 0.16 + UP * (high - 0.55 if v < 0 else high) for x, v, z in CORNERS], rough=0.004)
    ring_of(m, 2.6, 3.52, high, high + 0.26, 16, rough=0.006)
    ring_of(m, 3.02, 3.48, high + 0.26, high + 0.95, 14, 0.5, rough=0.006)
    for i in range(9):
        if i in (2, 6):
            continue
        a = i * 40
        ring_of(m, 3.02, 3.48, high + 0.95, high + 1.75, 2, 0, a, a + 24, rough=0.006)
        ring_of(m, 2.96, 3.54, high + 1.75, high + 1.88, 1, 0, a - 1, a + 25, rough=0.006)
    m.fan([(2.9 * math.cos(-t), high + 0.10, 2.9 * math.sin(-t)) for t in np.linspace(0, 2 * math.pi, 20, endpoint=False)], UP, ASHLAR, 0.6)
    # The springing of the lost arch, course over course further out.
    y = 4.9
    for row in range(8):
        h = 0.46
        reach = 3.05 + 0.10 + row**1.5 * 0.115
        z = -1.15
        while z < 1.1:
            w = r.uniform(0.6, 0.95)
            m.block((2.2, y, z), (reach + r.uniform(-0.08, 0.35 if row > 4 else 0.05), y + h, min(z + w, 1.2) - 0.012), tilt=0.02 if row > 4 else 0.005, chip=0.35 if row > 3 else 0.1)
            z += w
        y += h


@piece("portcullis", variants=1)
def portcullis(m):
    """The grate of the gate, stuck askew above the bell: 8.4 m wide, its spikes 5 m over the way."""
    for i in range(13):
        x = -4.2 + i * 0.7
        m.beam((x, 5.25, 0), (x, 9.0, 0), 0.10, 0.10, IRON, 0.012, 0.9)
        m.rings([[(x + a * k, y, b * k) for a, b in ((0.065, 0.065), (0.065, -0.065), (-0.065, -0.065), (-0.065, 0.065))] for k, y in ((0.1, 4.86), (1.0, 5.20), (1.0, 5.28))], IRON, 0.9, cap=False)
    for i in range(6):
        m.beam((-4.25, 5.45 + i * 0.66, 0.075), (4.25, 5.45 + i * 0.66, 0.075), 0.09, 0.05, IRON, 0.01, 0.9)
    m.move(0, None, (0, -7, 0))
    m.move(0, turn((0, 0, 1), math.radians(-5.5)) @ turn((1, 0, 0), math.radians(4)), (0, 7, 0))


# ---- the stone choir


def nets(field, lo, hi, step):
    """The surface on which `field(x, y, z)` is 0 (surface nets): points, normals, triangles."""
    axes = [np.arange(a, b + step, step) for a, b in zip(lo, hi)]
    d = field(*np.meshgrid(*axes, indexing="ij"))
    n = np.array(d.shape) - 1
    corner = lambda i, j, k: d[i : n[0] + i, j : n[1] + j, k : n[2] + k]
    inside = sum((corner(i, j, k) < 0).astype(int) for i in (0, 1) for j in (0, 1) for k in (0, 1))
    cell = (inside > 0) & (inside < 8)
    index = np.full(cell.shape, -1)
    index[cell] = np.arange(cell.sum())
    base = np.argwhere(cell).astype(float)
    total, hits = np.zeros_like(base), np.zeros(len(base))
    for axis in range(3):
        for u in (0, 1):
            for v in (0, 1):
                a = np.zeros(3, int)
                a[(axis + 1) % 3], a[(axis + 2) % 3] = u, v
                b = a.copy()
                b[axis] = 1
                da, db = corner(*a)[cell], corner(*b)[cell]
                cut = (da < 0) != (db < 0)
                t = np.where(cut, da / np.where(cut, da - db, 1), 0)
                total += cut[:, None] * (a + (b - a) * t[:, None])
                hits += cut
    p = (base + total / hits[:, None]) * step + [a[0] for a in axes]
    faces = []
    for axis in range(3):
        u, v = (axis + 1) % 3, (axis + 2) % 3
        lo_, hi_ = [slice(1, -1)] * 3, [slice(1, -1)] * 3
        lo_[axis], hi_[axis] = slice(0, -1), slice(1, None)
        a, b = d[tuple(lo_)] < 0, d[tuple(hi_)] < 0
        for sign_, where in ((1, a & ~b), (-1, ~a & b)):
            at = np.argwhere(where)
            if not len(at):
                continue
            shift = np.ones(3, int)
            shift[axis] = 0
            at = at + shift
            quad = []
            for du, dv in ((-1, -1), (0, -1), (0, 0), (-1, 0)):
                q = at.copy()
                q[:, u] += du
                q[:, v] += dv
                quad.append(index[tuple(q.T)])
            quad = np.stack(quad if sign_ > 0 else quad[::-1], 1)
            faces += [quad[:, [0, 1, 2]], quad[:, [0, 2, 3]]]
    e = step * 0.5
    grad = np.stack([field(*(p + e * np.eye(3)[i]).T) - field(*(p - e * np.eye(3)[i]).T) for i in range(3)], 1)
    return p, unit(grad), np.concatenate(faces)


def ball(x, y, z, at, size):
    """Distance to an ellipsoid, good enough near its surface."""
    q = np.sqrt(((x - at[0]) / size[0]) ** 2 + ((y - at[1]) / size[1]) ** 2 + ((z - at[2]) / size[2]) ** 2)
    return (q - 1) * min(size)


def limb(x, y, z, a, b, ra, rb):
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = b - a
    t = np.clip(((x - a[0]) * d[0] + (y - a[1]) * d[1] + (z - a[2]) * d[2]) / (d @ d), 0, 1)
    return np.sqrt((x - a[0] - d[0] * t) ** 2 + (y - a[1] - d[1] * t) ** 2 + (z - a[2] - d[2] * t) ** 2) - (ra + (rb - ra) * t)


def melt(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b + (a - b) * h - k * h * (1 - h)


def robed(pose, cut=None):
    """A singer in a long habit, 2.1 m, without the head; `cut` breaks it off above a height."""
    def field(x, y, z):
        t = np.clip(y / 1.62, 0, 1)
        angle = np.arctan2(z, x)
        fold = np.sin(angle * 11 + y * 0.9 + np.sin(angle * 3) * 1.4) * 0.030 * (1 - t) ** 0.8 + np.sin(angle * 5 - y * 1.3) * 0.018 * (1 - t * 0.6)
        wide = np.interp(t, [0, 0.08, 0.35, 0.62, 0.78, 0.93, 1.0], [0.44, 0.37, 0.29, 0.245, 0.265, 0.27, 0.15]) + fold
        deep = wide * np.interp(t, [0, 0.5, 1.0], [0.92, 0.80, 0.70])
        body = (np.sqrt((x / wide) ** 2 + (z / deep) ** 2) - 1) * deep * 0.92
        body = np.maximum(body, np.maximum(y - 1.70, -y))
        # The mantle over the shoulders ends in a hem above the elbows.
        k = np.clip((1.66 - y) / 0.52, 0, 1)
        rim = 0.13 + 0.235 * k**0.75 + 0.014 * np.sin(angle * 9 + 1.0) * k
        cape = (np.sqrt((x / rim) ** 2 + (z / (rim * 0.80)) ** 2) - 1) * rim * 0.75
        cape = np.maximum(cape, np.maximum(y - 1.68, 1.16 + 0.05 * np.cos(angle * 2) - y))
        out = np.minimum(body, cape)
        for s in (-1, 1):
            if pose == 1:  # hands folded on the breast
                elbow, wrist = (s * 0.31, 1.14, 0.10), (s * 0.06, 1.27, 0.27)
                hand = ball(x, y, z, (s * 0.028, 1.36, 0.28), (0.030, 0.095, 0.038))
                droop = ball(x, y, z, (s * 0.13, 1.12, 0.22), (0.10, 0.15, 0.075))
            elif pose == 2:  # arms lifted to both sides
                elbow, wrist = (s * 0.40, 1.24, 0.12), (s * 0.54, 1.50, 0.26)
                hand = ball(x, y, z, (s * 0.565, 1.64, 0.29), (0.045, 0.10, 0.028))
                droop = ball(x, y, z, (s * 0.50, 1.26, 0.20), (0.055, 0.25, 0.10))
            else:  # holding a book
                elbow, wrist = (s * 0.32, 1.12, 0.12), (s * 0.15, 1.17, 0.34)
                hand = ball(x, y, z, (s * 0.15, 1.18, 0.40), (0.040, 0.030, 0.065))
                droop = ball(x, y, z, (s * 0.21, 1.03, 0.26), (0.075, 0.15, 0.085))
            sleeve = np.minimum(limb(x, y, z, (s * 0.25, 1.48, 0.0), elbow, 0.095, 0.095), limb(x, y, z, elbow, wrist, 0.095, 0.085))
            out = melt(out, melt(sleeve, droop, 0.05), 0.035)
            out = np.minimum(out, hand)
        if pose == 3:
            for s in (-1, 1):
                page = np.maximum.reduce([np.abs(x * s - 0.115) - 0.115, np.abs((y - 1.235) - 0.26 * np.abs(x) - 0.55 * (z - 0.42)) - 0.018, np.abs(z - 0.40) - 0.145])
                out = np.minimum(out, page)
        if cut:
            out = np.maximum(out, y - cut - 0.07 * np.sin(x * 14 + 1) - 0.06 * np.sin(z * 17))
        return out
    return field


def hooded(lift):
    """The head in its hood: eyes shut, mouth wide open, turned up to the sky by `lift` degrees."""
    c, s = math.cos(math.radians(lift)), math.sin(math.radians(lift))
    neck = 1.60

    def field(x, y, z):
        y, z = neck + c * (y - neck) + s * z, -s * (y - neck) + c * z
        hood = melt(ball(x, y, z, (0, 1.85, -0.02), (0.185, 0.25, 0.215)), ball(x, y, z, (0, 2.03, -0.13), (0.085, 0.10, 0.12)), 0.08)
        hood = melt(hood, ball(x, y, z, (0, 1.62, -0.02), (0.20, 0.13, 0.18)), 0.06)
        hollow = ball(x, y, z, (0, 1.835, 0.17), (0.125, 0.185, 0.17))
        hood = np.maximum(hood, -hollow)
        face = melt(ball(x, y, z, (0, 1.86, 0.045), (0.108, 0.135, 0.125)), ball(x, y, z, (0, 1.745, 0.070), (0.070, 0.085, 0.085)), 0.04)
        face = melt(face, limb(x, y, z, (0, 1.885, 0.160), (0, 1.825, 0.190), 0.010, 0.019), 0.018)
        brow = np.minimum(ball(x, y, z, (-0.043, 1.868, 0.168), (0.030, 0.017, 0.030)), ball(x, y, z, (0.043, 1.868, 0.168), (0.030, 0.017, 0.030)))
        face = np.maximum(face, -brow)
        mouth = ball(x, y, z, (0, 1.752, 0.150), (0.034, 0.058, 0.085))
        return np.minimum(hood, np.maximum(face, -mouth))

    return field


def singer_at(m, pose, lift, base=0.30):
    """One singer on a low plinth, the face to the front."""
    m.block((-0.52, 0, -0.46), (0.52, base * 0.55, 0.50), chip=0.3)
    m.block((-0.46, base * 0.55, -0.41), (0.46, base, 0.44), rough=0.005, chip=0.15)
    tone = np.array([1.0, 1.0, 1.0]) * m.rng.uniform(0.92, 1.08)
    seed = m.rng.random()
    p, n, f = nets(robed(pose), (-0.70, -0.06, -0.52), (0.70, 1.76, 0.62), 0.060)
    m.add(p + UP * base, n, f, MARBLE, tone, seed)
    p, n, f = nets(hooded(lift), (-0.26, 1.46, -0.42), (0.26, 2.24, 0.36), 0.031)
    # The open mouth is black.
    c, s = math.cos(math.radians(lift)), math.sin(math.radians(lift))
    y, z = 1.60 + c * (p[:, 1] - 1.60) + s * p[:, 2], -s * (p[:, 1] - 1.60) + c * p[:, 2]
    deep = ball(p[:, 0], y, z, (0, 1.752, 0.150), (0.034, 0.058, 0.085)) < 0.004
    shade = np.where(deep & (z < 0.165), 0.10, 1.0)
    m.add(p + UP * base, n, f, MARBLE, tone * shade[:, None], seed)


@piece("singer", variants=3)
def singer(m):
    """Stone singers, 2.4 m: hands folded, arms lifted, with a book. All of them sing."""
    k = int(m.name[-1])
    singer_at(m, k, [20, 32, 14][k - 1])


@piece("singer_broken", variants=2)
def singer_broken(m):
    """What is left of a singer: the hem of the habit; the second lies on its face beside it."""
    base = 0.30
    m.block((-0.52, 0, -0.46), (0.52, base * 0.55, 0.50), chip=0.3)
    m.block((-0.46, base * 0.55, -0.41), (0.46, base, 0.44), rough=0.005, chip=0.15)
    second = m.name[-1] == "2"
    p, n, f = nets(robed(1, 0.52 if second else 0.95), (-0.70, -0.06, -0.52), (0.70, 1.76, 0.62), 0.065)
    m.add(p + UP * base, n, f, MARBLE, 1.0)
    if second:
        p, n, f = nets(hooded(10), (-0.26, 1.46, -0.42), (0.26, 2.24, 0.36), 0.036)
        spin = turn(UP, 0.9) @ turn((0, 0, 1), 1.35) @ turn((1, 0, 0), 0.3)
        m.add((p - [0, 1.85, 0]) @ spin.T + (0.95, 0.20, 0.55), n @ spin.T, f, MARBLE, 1.0)
        for _ in range(7):
            k = m.rng.uniform(0.10, 0.26)
            m.stone((m.rng.uniform(0.2, 1.4), k * 0.3, m.rng.uniform(-0.2, 1.1)), (k * 1.4, k * 0.8, k), MARBLE)


# ---- candles


def candle(m, at, high, thick, lit=True):
    at = np.asarray(at, float)
    turned(m, [(thick * 1.7, 0.0), (thick * 1.05, 0.025), (thick, high), (thick * 0.4, high - thick * 0.3)], WAX, 6, at, 1.0, hard=(2,))
    if lit:
        # A drop of light: six points.
        k = thick * 0.62
        p = np.array([(0, high + 0.005, 0), (k, high + 0.030, 0), (0, high + 0.030, k), (-k, high + 0.030, 0), (0, high + 0.030, -k), (0, high + 0.105, 0)]) + at
        f = [(0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 1), (5, 2, 1), (5, 3, 2), (5, 4, 3), (5, 1, 4)]
        m.add(p, p - p.mean(0), f, GLOW, FLAME)


def drip(m, at, radius, long=1.0, heading=0.0):
    """Old wax around the foot of candles: low, uneven, grey with the dust of years."""
    r = m.rng
    k = 9
    line = 1 + noise1(r, k + 1, 3)[:-1] * 0.5
    c, s = math.cos(heading), math.sin(heading)
    around = []
    for i in range(k):
        a = -i / k * 2 * math.pi
        x, z = math.cos(a) * line[i] * long, math.sin(a) * line[i]
        around.append((c * x + s * z, 0, -s * x + c * z))
    around = np.array(around) * radius
    m.rings([around + at, around * 0.72 + at + UP * 0.012, around * 0.25 + at + UP * 0.026], WAX, 0.34 * r.uniform(0.8, 1.15))


def flock(m, wide, groups):
    """Candles as people leave them: small groups, a thick one among thin ones, stubs between."""
    r = m.rng
    for i in range(groups):
        a, q = i * 2.39996 + r.uniform(-0.3, 0.3), wide * math.sqrt((i + 0.35) / groups)
        at = np.array([q * math.cos(a), 0, q * math.sin(a) * 0.8])
        drip(m, at, r.uniform(0.09, 0.15), r.uniform(1.0, 1.7), r.uniform(0, math.pi))
        tall = 1.15 - 0.55 * q / wide
        thick = r.random() < 0.45
        candle(m, at + UP * 0.012, r.uniform(0.20, 0.40) * tall, r.uniform(0.042, 0.058) if thick else r.uniform(0.026, 0.034), r.random() < 0.95)
        for _ in range(r.integers(1, 4)):
            b, w = r.uniform(0, 2 * math.pi), r.uniform(0.075, 0.14)
            stub = r.random() < 0.3
            candle(m, at + (w * math.cos(b), 0.006, w * math.sin(b)), r.uniform(0.03, 0.06) if stub else r.uniform(0.08, 0.26) * tall, r.uniform(0.022, 0.036), r.random() < (0.5 if stub else 0.9))


@piece("candle_floor", variants=3, soft=True, fire=(0, 0.05, 0), flames=True)
def candle_floor(m):
    """Candles on the bare floor."""
    k = int(m.name[-1]) - 1
    flock(m, [0.62, 0.44, 0.84][k], [8, 5, 12][k])


@piece("candle_few", variants=3, soft=True, flames=True)
def candle_few(m):
    """A handful for steps, ledges and laps; they shine, but light nothing."""
    k = int(m.name[-1]) - 1
    flock(m, [0.16, 0.24, 0.10][k], [2, 3, 1][k])


def adrift(m, spread, count):
    """Candles in shells of bark on still water."""
    r, spots = m.rng, []
    while len(spots) < count:
        a, w = r.uniform(0, 2 * math.pi), spread * math.sqrt(r.random())
        at = np.array([w * math.cos(a), 0.0, w * math.sin(a)])
        if all(np.hypot(*(at - o)[[0, 2]]) > 0.26 for o in spots):
            spots.append(at)
    for at in spots:
        wide = r.uniform(0.8, 1.25)
        turned(m, [(0.0, 0.003), (0.062 * wide, 0.002), (0.112 * wide, 0.046), (0.098 * wide, 0.050), (0.052 * wide, 0.018), (0.0, 0.016)], BARK, 9, at)
        candle(m, at + UP * 0.016, r.uniform(0.06, 0.17), r.uniform(0.024, 0.036), True)


@piece("candle_float", variants=3, soft=True, flames=True)
def candle_float(m):
    """Set adrift; they shine, but light nothing."""
    k = int(m.name[-1]) - 1
    adrift(m, [0.55, 0.35, 0.80][k], [4, 2, 6][k])


@piece("candle_drift", variants=2, soft=True, fire=(0, -0.05, 0), flames=True)
def candle_drift(m):
    """Set adrift, and enough of them to light the water."""
    k = int(m.name[-1]) - 1
    adrift(m, [0.70, 0.95][k], [7, 10][k])


@piece("candle_bank", variants=2, fire=(0, 0.75, 0.55), flames=True)
def candle_bank(m):
    """Three steps of stone full of candles, the wax hanging from them in beards. Its back is at z = 0."""
    r = m.rng
    wide = 1.0
    for y0, y1, z in ((0.0, 0.34, 0.98), (0.34, 0.66, 0.66), (0.66, 0.96, 0.34)):
        m.block((-wide, y0, 0.0), (0.02, y1, z), rough=0.008, chip=0.2)
        m.block((0.03, y0, 0.0), (wide, y1, z), rough=0.008, chip=0.2)
        for i in range(12):
            x = r.uniform(-wide * 0.95, wide * 0.95)
            long = r.uniform(0.08, 0.28)
            m.rod([(x, y1 + 0.01, z - 0.05), (x, y1 - 0.02, z + 0.014), (x, y1 - long, z + 0.010)], [0.035, 0.026, 0.004], WAX, 5, 0.95, cap=False)
    for y, z in ((0.34, 0.83), (0.66, 0.51), (0.96, 0.24), (0.96, 0.10)):
        count = 12
        for i in range(count):
            x = -wide * 0.90 + 2 * wide * 0.90 * (i + r.uniform(0.2, 0.8)) / count
            candle(m, (x, y + 0.004, z + r.uniform(-0.07, 0.07)), r.uniform(0.08, 0.36), r.uniform(0.022, 0.038), r.random() < 0.85)


@piece("candle_tree", variants=1, fire=(0, 1.45, 0), flames=True)
def candle_tree(m):
    """An iron stand with thirteen candles, as high as a man."""
    for i in range(3):
        a = i * 2 * math.pi / 3 + 0.5
        d = np.array([math.cos(a), 0, math.sin(a)])
        m.rod([d * 0.36, d * 0.30 + UP * 0.05, d * 0.06 + UP * 0.30, UP * 0.42], [0.030, 0.026, 0.022, 0.022], IRON, 6)
    m.rod([(0, 0.34, 0), (0, 1.72, 0)], 0.026, IRON, 7)
    for y in (0.75, 1.25):
        turned(m, [(0.026, y - 0.05), (0.058, y), (0.026, y + 0.05)], IRON, 7)
    for high, reach, count in ((1.30, 0.52, 7), (1.62, 0.30, 5)):
        m.rod(ring_path(reach, high + 0.06, 21), 0.014, IRON, 4, cap=False)
        for i in range(count):
            a = i / count * 2 * math.pi + high
            d = np.array([math.cos(a), 0, math.sin(a)])
            m.rod([UP * (high - 0.22), d * reach * 0.6 + UP * (high - 0.16), d * reach + UP * (high + 0.05)], 0.012, IRON, 4, cap=False)
            turned(m, [(0.012, high + 0.05), (0.052, high + 0.085), (0.052, high + 0.095), (0.0, high + 0.09)], IRON, 7, d * reach)
            candle(m, d * reach + UP * (high + 0.09), m.rng.uniform(0.08, 0.24), 0.026)
    turned(m, [(0.012, 1.72), (0.06, 1.76), (0.06, 1.77), (0.0, 1.765)], IRON, 7)
    candle(m, (0, 1.77, 0), 0.26, 0.032)


# ---- roofs above the picture: only their shadows are seen


def plate(m, solid, lo, hi, step, place, mat=SHADE, tint=1.0, back=1.0):
    """The part of a plane in which `solid(u, v)` is negative; `place(u, v)` puts it into the room."""
    us, vs = np.arange(lo[0], hi[0] + step / 2, step), np.arange(lo[1], hi[1] + step / 2, step)
    d = solid(*np.meshgrid(us, vs, indexing="ij"))
    polygons = []
    for j in range(len(vs) - 1):
        run = None
        for i in range(len(us)):
            full = i < len(us) - 1 and (d[i : i + 2, j : j + 2] < 0).all()
            if full and run is None:
                run = i
            if not full and run is not None:
                polygons.append([(us[run], vs[j]), (us[i], vs[j]), (us[i], vs[j + 1]), (us[run], vs[j + 1])])
                run = None
            if i == len(us) - 1 or full or (d[i : i + 2, j : j + 2] >= 0).all():
                continue
            corners = [(us[i], vs[j], d[i, j]), (us[i + 1], vs[j], d[i + 1, j]), (us[i + 1], vs[j + 1], d[i + 1, j + 1]), (us[i], vs[j + 1], d[i, j + 1])]
            q = []
            for (ax, ay, a), (bx, by, b) in zip(corners, corners[1:] + corners[:1]):
                if a < 0:
                    q.append((ax, ay))
                if (a < 0) != (b < 0):
                    t = a / (a - b)
                    q.append((ax + (bx - ax) * t, ay + (by - ay) * t))
            polygons.append(q)
    flat, f = [], []
    for q in polygons:
        base = len(flat)
        flat += q
        f += [(base, base + k, base + k + 1) for k in range(1, len(q) - 1)]
    flat, same = np.unique(np.round(np.array(flat, float), 4), axis=0, return_inverse=True)
    p, f = np.array([place(*at) for at in flat], float), same.reshape(-1)[np.array(f)]
    n = unit(np.cross(p[f[0][1]] - p[f[0][0]], p[f[0][2]] - p[f[0][0]]))
    uv = None if mat == SHADE else flat
    m.add(p, np.tile(n, (len(p), 1)), f, mat, tint, uv=uv)
    m.add(p - n * 0.04 * (mat != SHADE), np.tile(-n, (len(p), 1)), f[:, ::-1], mat, np.asarray(tint) * back, uv=uv)


def box(u, v, u0, v0, u1, v1):
    return np.maximum.reduce([u0 - u, u - u1, v0 - v, v - v1])


def window(u, v, x, sill, spring, span, sharp=1.0):
    """Negative inside a pointed opening."""
    r = span * sharp
    h = np.maximum(v - spring, 0)
    half = np.where(h < r, np.sqrt(np.maximum(r * r - h * h, 0)) - (r - span / 2), -1.0)
    return np.maximum(np.abs(u - x) - half, sill - v)


def tatters(m, count, wide, deep, least, most, near=0.0):
    """Holes that time tore into a roof: negative inside."""
    r = m.rng
    holes = [(r.uniform(-wide, wide), r.uniform(-deep, deep), r.uniform(least, most), r.uniform(0.6, 1.5), r.uniform(0, 6.3)) for _ in range(count)]

    def field(u, v):
        out = np.full(np.shape(u), 9.0)
        for x, y, size, long, spin in holes:
            a = np.arctan2(v - y, (u - x) * long)
            out = np.minimum(out, np.hypot((u - x) * long, v - y) - size * (1 + 0.28 * np.sin(a * 3 + spin) + 0.17 * np.sin(a * 7 + spin * 2)))
        return out
    return field


@piece("roof_choir", variants=1, soft=True)
def roof_choir(m):
    """Over the choir hall, 25 m wide and 37 m deep: the middle of the vault has fallen between its ribs."""
    high = 10.0
    holes = tatters(m, 9, 11, 17, 0.25, 0.7)

    def solid(u, v):
        d = box(u, v, -13.2, -19.4, 13.2, 19.6)
        # Between two ribs the light falls in as through a pointed door, its tip to the south.
        for k in range(4):
            foot = -16.0 + k * 8.6
            d = np.maximum(d, -window(u, v, 0.0, foot, foot + 2.6, 5.4 - 0.5 * (k % 2), 0.9))
        return np.maximum(d, -holes(u, v))

    plate(m, solid, (-13.2, -19.4), (13.2, 19.6), 0.4, lambda u, v: (u, high, v))
    # The north wall above its windows, with three tall lights over the seal.
    wall = lambda u, v: np.maximum.reduce([box(u, v, -13.2, 3.4, 13.2, high + 1.5), -window(u, v, 0, 5.0, 8.6, 1.7), -window(u, v, -2.6, 5.0, 7.7, 1.3), -window(u, v, 2.6, 5.0, 7.7, 1.3)])
    plate(m, wall, (-13.2, 3.4), (13.2, high + 1.5), 0.3, lambda u, v: (u, v, -18.7))


@piece("roof_hall", variants=1, soft=True)
def roof_hall(m):
    """Over the Matron's hall, 38 m wide and 45 m deep, with the north wall beside the rose window."""
    high = 17.5
    holes = tatters(m, 12, 17, 20, 0.25, 0.75)
    # Where the first bay fell in, the moon stands in the way between the singers.
    plate(m, lambda u, v: np.maximum.reduce([box(u, v, -20, -22.5, 20, 23.5), -holes(u, v), -window(u, v, 0.0, -7.0, -3.6, 4.6, 0.9)]), (-20, -22.5), (20, 23.5), 0.5, lambda u, v: (u, high, v))
    for s in (-1, 1):
        solid = lambda u, v: np.maximum.reduce([box(u, v, 6.6, 3.6, 20, 20.5), -window(u, v, 9.6, 6.6, 11.6, 1.7), -window(u, v, 13.0, 6.6, 10.6, 1.4)])
        plate(m, solid, (6.6, 3.6), (20, 20.5), 0.4, lambda u, v: (s * u, v, -21.5))


@piece("roof_crypt", variants=1, soft=True)
def roof_crypt(m):
    """Over the ossuary, 26 m by 24 m: dark but for one round eye and a few cracks."""
    high = 6.5
    holes = tatters(m, 7, 11, 10, 0.12, 0.35)
    solid = lambda u, v: np.maximum.reduce([box(u, v, -13, -14, 13, 12), 1.9 - np.hypot(u, v + 4.0), -holes(u, v)])
    plate(m, solid, (-13, -14), (13, 12), 0.35, lambda u, v: (u, high, v))
    plate(m, lambda u, v: box(u, v, -13, 3.0, 13, high), (-13, 3.0), (13, high), 0.5, lambda u, v: (u, v, -11.6))


@piece("rose_wall", variants=1)
def rose_wall(m):
    """The wall behind the throne, 14 m wide and 19 m high: a rose window that something broke from outside."""
    r = m.rng
    middle, wide = 12.2, 5.3
    masonry(m, 14.0, 4.9, thick=1.0, plinth=True, through=True)
    y = 4.9
    while y < 19.2:
        h = r.uniform(0.82, 1.05)
        yc = y + h / 2
        half = math.sqrt(max((wide + 0.35) ** 2 - (yc - middle) ** 2, 0.0))
        spans = [(-7.0, 7.0)] if half == 0 else [(-7.0, -half), (half, 7.0)]
        for a, b in spans:
            x = a
            while x < b - 0.05:
                w = r.uniform(1.4, 2.4)
                if b - x - w < 0.7:
                    w = b - x
                m.block((x, y, -0.45), (x + w, y + h, 0.45 + r.normal(0, 0.012)), tilt=0.004)
                x += w
        y += h
    count = 40
    for i in range(count):
        a, b = (i + 0.02) / count * 2 * math.pi, (i + 0.98) / count * 2 * math.pi
        for lo, hi, z in ((wide, wide + 0.55, 0.60),):
            m.hexa([((hi if q[0] > 0 else lo) * math.cos(b if q[1] > 0 else a), middle + (hi if q[0] > 0 else lo) * math.sin(b if q[1] > 0 else a), z * q[2]) for q in CORNERS], rough=0.004, chip=0.08)
    bar = [(-0.085, -0.17), (0.085, -0.17), (0.11, 0.0), (0.085, 0.17), (-0.085, 0.17), (-0.11, 0.0)]
    flat = np.array([0.0, 0.0, 1.0])
    # The lower right of the window is gone.
    lost = lambda a: (math.degrees(a) % 360) > 268 and (math.degrees(a) % 360) < 352

    def tracery(points, share=1.0):
        points = np.asarray(points, float)
        points = points[: max(2, round(len(points) * share))]
        if len(points) > 1:
            m.sweep(np.column_stack([points[:, 0], points[:, 1] + middle, np.zeros(len(points))]), bar, flat)

    polar = lambda radius, a: (radius * math.cos(a), radius * math.sin(a))
    tracery([polar(0.95, a) for a in np.linspace(0, 2 * math.pi, 25)])
    for i in range(6):
        a = i / 6 * 2 * math.pi
        tracery([polar(0.02, a), polar(0.92, a)])
    for i in range(12):
        a, wing = i / 12 * 2 * math.pi, math.pi / 12
        if not lost(a):
            tracery([polar(1.0, a), polar(3.15, a)])
        elif r.random() < 0.7:
            tracery([polar(1.0, a), polar(r.uniform(1.3, 2.2), a)])
        mid = a + wing
        if not lost(mid):
            # The head of a petal between two spokes, and the eye above it.
            tracery([(np.array(polar(3.15, mid)) + 0.80 * np.array([math.cos(t), math.sin(t)])) for t in np.linspace(mid - math.pi / 2 - 0.1, mid + math.pi / 2 + 0.1, 9)])
            tracery([(np.array(polar(4.62, a)) + 0.62 * np.array([math.cos(t), math.sin(t)])) for t in np.linspace(0, 2 * math.pi, 14)])
        else:
            tracery([(np.array(polar(3.15, mid)) + 0.80 * np.array([math.cos(t), math.sin(t)])) for t in np.linspace(mid - math.pi / 2 - 0.1, mid + math.pi / 2 + 0.1, 9)], r.uniform(0.0, 0.5))
    # Tight against the moon.
    solid = lambda u, v: np.maximum(box(u, v, -7.4, 0.0, 7.4, 20.5), wide + 0.12 - np.hypot(u, v - middle))
    plate(m, solid, (-7.4, 0.0), (7.4, 20.5), 0.35, lambda u, v: (u, v, -0.40))
    # Blind arches at the height of the throne.
    for i in range(6):
        x = -5.75 + i * 2.3
        line = lancet(x, 2.6, 1.7, 7, 0.95)
        pts = np.array([(x - 0.85, 0.5), *line, (x + 0.85, 0.5)])
        m.sweep(np.column_stack([pts, np.full(len(pts), 0.52)]), [(-0.12, -0.05), (0.12, -0.05), (0.12, 0.10), (0.05, 0.16), (-0.05, 0.16), (-0.12, 0.10)], (0, 0, 1))


# ---- the throne and the organ


def pipe(m, at, radius, high, tint, lean=0.0):
    """An organ pipe with its mouth to the front."""
    foot = radius * 2.6
    start = m.mark()
    turned(m, [(radius * 0.25, 0.0), (radius, foot), (radius, high), (radius * 0.86, high), (radius * 0.86, high - radius * 3)], BRONZE, 10, tint=tint, hard=(1, 2, 3))
    y = foot + radius * 0.5
    m.block((-radius * 0.62, y, radius * 0.62), (radius * 0.62, y + radius * 0.75, radius * 0.93), mat=IRON, tint=0.12, bevel=0.004, rough=0, chip=0)
    p = np.array([(-radius * 0.60, y + radius * 0.8, radius * 0.96), (radius * 0.60, y + radius * 0.8, radius * 0.96), (0, y + radius * 2.4, radius * 1.03)])
    m.add(p, [(0, 0.3, 1)] * 3, [(0, 1, 2)], BRONZE, np.asarray(tint) * 1.3)
    m.move(start, turn((0, 0, 1), lean), at)


@piece("organ", variants=2)
def organ(m):
    """Four metres of organ, its pipes in a case of black oak; many of them are bent or gone."""
    r = m.rng
    broken = m.name[-1] == "2"
    m.block((-2.0, 0, -0.55), (2.0, 0.22, 0.75), chip=0.1)
    for x in (-1.92, -0.66, 0.66, 1.92):
        m.beam((x, 0.2, 0), (x, 4.4 if abs(x) < 1 else 3.7, 0), 0.16, 0.30, PLANKS, 0.02, 0.62)
        turned(m, [(0.02, 0.0), (0.10, 0.08), (0.05, 0.20), (0.0, 0.42)], PLANKS, 7, (x, 4.4 if abs(x) < 1 else 3.7, 0), 0.62)
    m.beam((-1.95, 1.12, 0.10), (1.95, 1.12, 0.10), 0.52, 0.14, PLANKS, 0.02, 0.66)
    for i in range(12):
        x = -1.75 + i * 0.318
        m.block((x - 0.14, 0.26, 0.10), (x + 0.14, 1.04, 0.16), mat=PLANKS, tint=0.55, bevel=0.012, rough=0, chip=0)
    for lo, hi, peak in ((-1.84, -0.74, 3.4), (-0.58, 0.58, 4.2), (0.74, 1.84, 3.4)):
        count = 6
        for i in range(count):
            t = (i + 0.5) / count
            x = lo + (hi - lo) * t
            high = (peak - 1.2) * (0.72 + 0.28 * (1 - abs(2 * t - 1) if peak > 4 else abs(2 * t - 1)))
            if broken and r.random() < 0.30:
                if r.random() < 0.5:
                    pipe(m, (x, 1.19, 0.12), 0.082, high * r.uniform(0.3, 0.6), GREEN * 0.9, r.uniform(-0.25, 0.25))
                continue
            pipe(m, (x, 1.19, 0.12), 0.082, high, GREEN * r.uniform(0.85, 1.15), r.normal(0, 0.012))
        line = np.array([(lo, peak - 0.35), ((lo + hi) / 2, peak + 0.30), (hi, peak - 0.35)])
        m.sweep(np.column_stack([line, np.full(3, 0.14)]), [(-0.06, -0.08), (0.06, -0.08), (0.06, 0.10), (-0.06, 0.10)], (0, 0, 1), PLANKS, 0.62, uv=True)
    if broken:
        for k in range(3):
            start = m.mark()
            pipe(m, (0, 0, 0), 0.085, r.uniform(1.2, 2.0), GREEN)
            m.move(start, turn(UP, r.uniform(-1.2, 1.2)) @ turn((1, 0, 0), math.pi / 2), (r.uniform(-1.4, 0.6), 0.09, 0.95 + 0.25 * k))


@piece("throne", variants=1)
def throne(m):
    """The seat of the Matron: organ pipes stand behind it like a crown, 6 m high."""
    for h, y0, y1, z in ((3.0, 0, 0.20, 2.5), (2.4, 0.20, 0.40, 2.0), (1.8, 0.40, 0.60, 1.5)):
        for i in range(4):
            a, b = -h + i * h / 2, -h + (i + 1) * h / 2
            m.block((a + 0.01, y0, -1.5), (b - 0.01, y1, z), chip=0.2, rough=0.008)
    m.block((-0.72, 0.60, -0.55), (0.72, 1.12, 0.62), rough=0.005, tint=0.75)
    m.block((-0.80, 1.12, -0.55), (0.80, 1.22, 0.70), rough=0.004, tint=0.8)
    for s in (-1, 1):
        m.block((s * 0.80 - 0.15, 0.60, -0.55), (s * 0.80 + 0.15, 1.62, 0.55), rough=0.005, tint=0.75)
        m.block((s * 0.80 - 0.20, 1.62, -0.60), (s * 0.80 + 0.20, 1.76, 0.66), rough=0.004, tint=0.8)
        bell(m, 0.17, (s * 0.80, 1.76, 0.42), 12, clapper=False)
    m.extrude([(-0.80, 1.2), (0.80, 1.2), (0.80, 3.0), (0.45, 3.5), (0.0, 4.1), (-0.45, 3.5), (-0.80, 3.0)], 0.30, tint=0.72, bevel=0.05)
    m.move(m.mark() - 5, None, (0, 0, -0.68))
    # Two wings of pipes that open to the front, the longest beside the seat.
    for s in (-1, 1):
        for i in range(9):
            t = i / 8
            x = s * (1.05 + 1.95 * t**0.9)
            z = -0.95 + 1.15 * t**1.8
            high = 5.6 - 3.1 * t**0.8 + (0.35 if i % 2 else 0.0)
            pipe(m, (x, 0.42 + 0.0 * t, z), 0.145 - 0.045 * t, high, GREEN * m.rng.uniform(0.85, 1.12), -s * (0.02 + 0.10 * t))
    for i in range(5):
        x = -0.60 + i * 0.30
        pipe(m, (x, 0.60, -1.08), 0.125, 5.7 - 0.5 * abs(i - 2), GREEN)
    for y in (1.9, 3.1):
        line = np.array([(s * (1.05 + 1.95 * t**0.9), y - 0.75 * t, -0.95 + 1.15 * t**1.8 + 0.17) for s, ts in ((-1, np.linspace(1, 0, 7)), (1, np.linspace(0, 1, 7))) for t in ts])
        m.rod(line, 0.035, IRON, 5, 0.8)


# ---- the soul font


@piece("font_basin", variants=1, fire=(0, 0.95, 0))
def font_basin(m):
    """A round basin on two steps, 5 m across; the water in it shines."""
    for radius, y0, y1, count in ((3.55, 0.0, 0.17, 22), (3.05, 0.17, 0.34, 20)):
        ring_of(m, radius - 0.75, radius, y0, y1, count, rough=0.006, chip=0.15)
    ring_of(m, 1.80, 2.32, 0.34, 0.52, 16, rough=0.005)
    ring_of(m, 1.86, 2.18, 0.52, 0.96, 16, 0.5, rough=0.004)
    ring_of(m, 1.80, 2.36, 0.96, 1.12, 16, rough=0.005, chip=0.15)
    for i in range(16):
        a = (i + 0.5) / 16 * 2 * math.pi
        out = np.array([math.cos(a), 0, math.sin(a)])
        turned(m, [(0.085, 0.52), (0.085, 0.57), (0.055, 0.61), (0.055, 0.84), (0.09, 0.93), (0.09, 0.96)], ASHLAR, 7, out * 2.24, m.tone())
    turned(m, [(1.95, 0.90), (0.0, 0.90)], MARBLE, 24, tint=0.05)
    turned(m, [(1.88, 1.12), (1.82, 0.90)], MARBLE, 24, tint=0.3)


@piece("font_light", variants=1, held=True)
def font_light(m):
    """What burns in the water of the font: breaths that circle inwards."""
    for i in range(5):
        a = i / 5 * 2 * math.pi
        t = np.linspace(0, 1, 15)
        radius = 1.70 * (1 - t) ** 0.8 + 0.06
        ang = a + t * 4.2
        line = np.column_stack([radius * np.cos(ang), 0.93 + 0.015 * np.sin(t * 9 + i), radius * np.sin(ang)])
        m.rod(line, 0.065 * np.sin(np.clip(t * 3.4 + 0.12, 0, math.pi / 2)) * (1 - t * 0.55) + 0.004, GLOW, 5, SOUL * 0.9, cap=False)
    m.rod(ring_path(1.80, 0.935, 41), 0.022, GLOW, 4, SOUL * 0.7, cap=False)


SIGNS = {
    "1": [[(-0.13, 0.16), (-0.19, 0.02), (-0.13, -0.13), (0, -0.19), (0.13, -0.13), (0.19, 0.02), (0.13, 0.16)], [(-0.075, -0.02), (0, 0.07), (0.075, -0.02), (0, -0.12), (-0.075, -0.02)]],  # a hood and an open mouth
    "2": [[(-0.17, -0.12), (-0.11, -0.02), (-0.09, 0.10), (0, 0.18), (0.09, 0.10), (0.11, -0.02), (0.17, -0.12), (-0.17, -0.12)], [(0, -0.12), (0, -0.20)]],  # a bell
    "3": [[(-0.20, 0.03), (-0.13, -0.10), (0, -0.14), (0.13, -0.10), (0.20, 0.03), (-0.20, 0.03)], [(0, 0.20), (-0.05, 0.12), (0, 0.075), (0.05, 0.12), (0, 0.20)]],  # a drop over a bowl
}


@piece("choir_seal", variants=3, held=True)
def choir_seal(m):
    """The seals of the choir, 0.9 m across; cold fire stands in their signs."""
    from relics import disc

    disc(m, [(0.0001, -0.055), (0.43, -0.055), (0.455, -0.03), (0.455, 0.03), (0.43, 0.06), (0.36, 0.06), (0.345, 0.03)], BRONZE, GREEN * 1.2, 36)
    disc(m, [(0.345, 0.03), (0.0001, 0.03)], IRON, 0.5, 36)
    for i in range(12):
        a = i / 12 * 2 * math.pi
        turned(m, [(0.034, 0.0), (0.026, 0.022), (0.016, 0.046), (0.0, 0.05)], BRONZE, 6, (0.395 * math.cos(a), 0.395 * math.sin(a) - 0.024, 0.075), BRIGHT)
    round_ = [(0.27 * math.cos(t), 0.27 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 33)]
    for line, thick in [(round_, 0.012)] + [(q, 0.018) for q in SIGNS[m.name[-1]]]:
        m.rod(np.array([(x, y, 0.045) for x, y in line]), thick, GLOW, 5, SOUL)


# ---- what a choir needs


@piece("stall", variants=1)
def stall(m):
    """Five seats of black oak for the choir, 4 m; their backs stand at a wall."""
    oak = lambda k=1.0: m.tone(0.05) * 0.62 * k
    plank = lambda lo, hi, k=1.0: m.block(lo, hi, mat=PLANKS, tint=oak(k), bevel=0.012, rough=0, chip=0)
    plank((-2.0, 0.0, -0.10), (2.0, 0.16, 1.35), 0.8)
    for i in range(6):
        x = -1.95 + i * 0.78
        plank((x - 0.04, 0.16, 0.0), (x + 0.04, 0.92, 0.56))
        plank((x - 0.06, 0.92, 0.0), (x + 0.06, 1.00, 0.62), 1.1)
        plank((x - 0.04, 1.00, 0.0), (x + 0.04, 2.42, 0.10))
        turned(m, [(0.02, 0.0), (0.07, 0.05), (0.035, 0.12), (0.0, 0.28)], PLANKS, 6, (x, 2.62, 0.10), 0.66)
    for i in range(5):
        x = -1.56 + i * 0.78
        plank((x - 0.35, 0.16, 0.0), (x + 0.35, 2.42, 0.045), 0.85)
        if i != 3:
            plank((x - 0.35, 0.50, 0.03), (x + 0.35, 0.56, 0.50), 1.05)
        line = np.column_stack([lancet(x, 1.86, 0.60, 5, 0.9), np.full(9, 0.06)])
        m.sweep(np.vstack([[(x - 0.30, 1.10, 0.06)], line, [(x + 0.30, 1.10, 0.06)]]), [(-0.022, -0.02), (0.022, -0.02), (0.022, 0.035), (-0.022, 0.035)], (0, 0, 1), PLANKS, 0.7)
    plank((-2.02, 2.42, -0.06), (2.02, 2.62, 0.42), 0.95)
    # The desk before them.
    plank((-1.98, 0.16, 1.08), (1.98, 0.88, 1.15), 0.9)
    m.beam((-2.0, 0.93, 1.06), (2.0, 0.93, 1.06), 0.36, 0.05, PLANKS, 0.012, 0.68, roll=0.35)
    for x in (-1.96, 0, 1.96):
        plank((x - 0.05, 0.16, 0.98), (x + 0.05, 0.92, 1.22))


@piece("gallery", variants=1)
def gallery(m):
    """A gallery on two arches, 4 m wide and 2 m deep, its rail 4.1 m high; its back stands at a wall."""
    holes = [(-1.0, 0.0, 1.55, 1.46, 1.0), (1.0, 0.0, 1.55, 1.46, 1.0)]
    start = m.mark()
    masonry(m, 4.0, 3.0, thick=0.46, openings=holes, through=True, plinth=False)
    for hole in holes:
        opening(m, *hole, thick=0.46, tracery=False)
    m.move(start, None, (0, 0, 0.72))
    for x in (-1.0, 1.0):
        shaft(m, (x - 0.86 * (1 if x > 0 else -1), 0, 1.02), 0.09, 1.55)
    for i in range(4):
        m.block((-2.0 + i, 3.0, -1.0), (-1.012 + i, 3.24, 1.10 + m.rng.normal(0, 0.012)), chip=0.2)
    for i in range(8):
        if i != 5:
            turned(m, [(0.10, 3.24), (0.10, 3.30), (0.055, 3.36), (0.085, 3.52), (0.05, 3.80), (0.10, 3.88), (0.10, 3.94)], ASHLAR, 7, (-1.75 + i * 0.5, 0, 0.86), m.tone())
    for a, b in ((-2.0, -0.7), (-0.69, 0.62), (0.63, 2.0)):
        m.block((a, 3.94, 0.68), (b - 0.01, 4.10, 1.04), chip=0.25, rough=0.006)


@piece("wall_niche", variants=2)
def wall_niche(m):
    """A wall with two niches; in each of them somebody of stone sings."""
    k = int(m.name[-1])
    holes = [(-0.98, 0.52, 2.45, 1.12, 0.9), (0.98, 0.52, 2.45, 1.12, 0.9)]
    masonry(m, 4.0, 4.7, openings=holes, through=True)
    for hole in holes:
        opening(m, *hole, tracery=False)
        panel(m, [(hole[0] - 0.6, 0.4, -0.30), (hole[0] + 0.6, 0.4, -0.30), (hole[0] + 0.6, 3.6, -0.30), (hole[0] - 0.6, 3.6, -0.30)], MASONRY, 0.32)
    coping(m, -2, 2, 4.7)
    for x, pose, lift in ((-0.98, k, 18), (0.98, 4 - k if k == 1 else 1, 24)):
        if k == 2 and x > 0:
            p, n, f = nets(robed(1, 0.8), (-0.70, -0.06, -0.52), (0.70, 1.76, 0.62), 0.07)
            m.add(p + (x, 0.54, 0), n, f, MARBLE, 1.0)
            continue
        p, n, f = nets(robed(1 if pose == 2 else pose), (-0.70, -0.06, -0.52), (0.70, 1.76, 0.62), 0.07)
        m.add(p + (x, 0.54, 0), n, f, MARBLE, 1.0)
        p, n, f = nets(hooded(lift), (-0.26, 1.46, -0.42), (0.26, 2.24, 0.36), 0.036)
        c, d = math.cos(math.radians(lift)), math.sin(math.radians(lift))
        y, z = 1.60 + c * (p[:, 1] - 1.60) + d * p[:, 2], -d * (p[:, 1] - 1.60) + c * p[:, 2]
        deep = (ball(p[:, 0], y, z, (0, 1.752, 0.150), (0.034, 0.058, 0.085)) < 0.005) & (z < 0.165)
        m.add(p + (x, 0.54, 0), n, f, MARBLE, np.where(deep, 0.10, 1.0)[:, None] * np.ones(3))


def skull(m, at, spin, size=1.0):
    start = m.mark()
    turned(m, [(0.0, -0.085), (0.055, -0.06), (0.082, 0.0), (0.075, 0.055), (0.0, 0.095)], BONE, 9)
    m.move(start, np.diag([0.92, 1.0, 1.22]))
    m.block((-0.045, -0.115, 0.02), (0.045, -0.05, 0.095), mat=BONE, bevel=0.01, rough=0.004, chip=0)
    for s in (-1, 1):
        m.block((s * 0.034 - 0.017, -0.022, 0.07), (s * 0.034 + 0.017, 0.018, 0.099), mat=BONE, tint=0.08, bevel=0.005, rough=0, chip=0)
    m.move(start, turn(UP, spin) * size, at)


@piece("burial", variants=2)
def burial(m):
    """A wall of graves, 3.2 m high: the ringers lie in its shelves, each with a hand bell."""
    r = m.rng
    floor = [0.34, 1.16, 1.98]
    m.block((-2.0, 0, -0.45), (0.02, 0.34, 0.50), chip=0.15)
    m.block((0.03, 0, -0.45), (2.0, 0.34, 0.50), chip=0.15)
    for y in floor:
        for x in (-1.88, 0.0, 1.88):
            m.block((x - 0.12, y, -0.45), (x + 0.12, y + 0.62, 0.42), chip=0.15)
        for a, b in ((-2.0, -0.55), (-0.54, 0.72), (0.73, 2.0)):
            m.block((a, y + 0.62, -0.45), (b - 0.012, y + 0.82, 0.47 + r.normal(0, 0.012)), chip=0.25)
        for s in (-1, 1):
            x0, x1 = (-1.76, -0.12) if s < 0 else (0.12, 1.76)
            panel(m, [(x0, y, -0.28), (x1, y, -0.28), (x1, y + 0.62, -0.28), (x0, y + 0.62, -0.28)], MASONRY, 0.16)
            if r.random() < 0.16:
                continue
            # A sleeper: skull, ribs under a shroud, long bones.
            skull(m, (x0 + 0.24, y + 0.10, 0.10), 1.2 + r.normal(0, 0.3))
            sweep = np.array([(x0 + 0.42 + t * 1.0, y + 0.03 + 0.13 * math.sin(math.pi * min(t * 1.15, 1)) ** 0.7, 0.10) for t in np.linspace(0, 1, 9)])
            m.sweep(sweep, [(-0.20, -0.05), (0.20, -0.05), (0.17, 0.03), (0.06, 0.075), (-0.06, 0.075), (-0.17, 0.03)], (0, 1, 0), CLOTH, np.array([0.36, 0.33, 0.28]), uv=True)
            for _ in range(2):
                a = np.array([x0 + r.uniform(0.5, 1.2), y + 0.03, r.uniform(0.22, 0.36)])
                m.rod([a, a + (r.uniform(0.25, 0.4), 0.01, r.uniform(-0.06, 0.06))], 0.017, BONE, 5)
            start = m.mark()
            bell(m, 0.075, (0, 0, 0), 8, clapper=False, loops=False)
            m.rod([(0, 0.11, 0), (0, 0.23, 0)], 0.014, PLANKS, 5)
            if r.random() < 0.5:
                m.move(start, turn((0, 0, 1), 1.4), (0, 0.06, 0))
            m.move(start, None, (x0 + 0.60, y + 0.005, 0.36))
    top = floor[-1] + 0.82
    for a, b in ((-2.0, -0.9), (-0.89, 0.35), (0.36, 1.3), (1.31, 2.0)):
        if m.name[-1] == "2" and a > 0:
            continue
        m.block((a, top, -0.45), (b - 0.012, top + 0.40, 0.45), chip=0.2)


@piece("bell_rope", variants=2, soft=True)
def bell_rope(m):
    """The rope of a bell far above; the wool of its grip is worn by hands."""
    r = m.rng
    low = [0.95, 0.35][int(m.name[-1]) - 1]
    sway = r.uniform(0, 6.3)
    line = np.array([(0.05 * math.sin(y * 0.9 + sway), y, 0.05 * math.cos(y * 0.7 + sway)) for y in np.linspace(7.5, low, 16)])
    m.rod(line, 0.021, CLOTH, 5, np.array([0.55, 0.47, 0.34]), cap=False)
    grip = np.array([line[-1] + (0, y, 0) for y in (0.95, 0.90, 0.55, 0.20, 0.15)]) if low > 0.5 else np.array([line[-1] + (0, y, 0) for y in (1.55, 1.50, 1.15, 0.80, 0.75)])
    m.rod(grip, [0.024, 0.047, 0.050, 0.047, 0.024], CLOTH, 7, np.array([0.55, 0.13, 0.11]), cap=False)
    end = line[-1]
    m.rod(np.array([end, end + (0.05, -0.10, 0), end + (0.0, -0.17, 0.02), end + (-0.05, -0.10, 0), end + (0, 0.02, 0)]), 0.017, CLOTH, 5, np.array([0.55, 0.47, 0.34]))


@piece("crown_fallen", variants=1, soft=True, fire=(0.5, 0.40, 0.4), flames=True)
def crown_fallen(m):
    """A ring of candles, 3.4 m across, that came down from the vault; some still burn."""
    r = m.rng
    m.rod(ring_path(1.65, 0.0, 37), 0.032, IRON, 5, cap=False)
    m.rod(ring_path(1.65, 0.15, 37), 0.022, IRON, 5, cap=False)
    m.rod(ring_path(0.75, 0.05, 25), 0.024, IRON, 5, cap=False)
    for i in range(16):
        a = i / 16 * 2 * math.pi
        d = np.array([math.cos(a), 0, math.sin(a)])
        m.rod([d * 1.65, d * 1.65 + UP * 0.20], 0.012, IRON, 4, cap=False)
        turned(m, [(0.012, 0.18), (0.062, 0.215), (0.062, 0.225), (0.0, 0.22)], IRON, 7, d * 1.65)
        if i % 4 == 0:
            m.rod([d * 0.75 + UP * 0.05, d * 1.65], 0.020, IRON, 5, cap=False)
        if r.random() < 0.8:
            candle(m, d * 1.65 + UP * 0.22, r.uniform(0.07, 0.22), 0.028, -0.5 < a - 0.8 < 1.6 or r.random() < 0.15)
    m.move(0, turn((0.8, 0, 0.6), 0.10), (0, 0.12, 0))
    for k in range(3):
        a = k * 2.1 + 0.4
        start = np.array([math.cos(a) * 1.6, 0.2, math.sin(a) * 1.6])
        chain(m, start, start * 0.2 + (0.5 * math.cos(k * 4), -0.02, 0.6 * math.sin(k * 3)), 0.02, 16, 0.026)
    drip(m, np.array([0.8, 0.0, 0.9]), 0.3, 1.6, 0.7)
    drip(m, np.array([1.3, 0.0, 0.2]), 0.2)


# ---- the drowned town


def slate_roof(m, long, wide, high, holes, tint=0.8):
    """Two sides of slate over rafters, ridge along x; what fell in shows the timber."""
    r = m.rng
    side = math.hypot(wide / 2, high)
    for s in (-1, 1):
        slope = np.array([0, -high, s * wide / 2]) / side
        torn = tatters(m, holes, long / 2, side / 2, 0.35, 0.95)
        rim = r.uniform(0, 6.3)
        solid = lambda u, v: np.maximum(box(u, v, -long / 2 + 0.16 * np.sin(v * 5 + rim), 0.0, long / 2 - 0.16 * np.sin(v * 4 + rim * 2), side), -torn(u, v - side / 2))
        plate(m, solid, (-long / 2 - 0.2, 0), (long / 2 + 0.2, side), 0.28, lambda u, v: np.array([u, high, 0]) + slope * v, SLATES, tint, 0.45)
        for i in range(round(long / 0.75) + 1):
            x = -long / 2 + 0.05 + i * (long - 0.1) / round(long / 0.75)
            if r.random() < 0.9:
                m.beam(np.array([x, high - 0.12, 0]), np.array([x, high - 0.12, 0]) + slope * side * r.uniform(0.8, 1.0), 0.10, 0.13, PLANKS, 0.01, 0.6)
    x = -long / 2
    while x < long / 2 - 0.1:
        w = min(r.uniform(0.35, 0.5), long / 2 - x)
        if r.random() < 0.88:
            m.block((x, high - 0.05, -0.12), (x + w - 0.01, high + 0.10, 0.12), tilt=0.03, chip=0.3)
        x += w


def lit_window(m, x, side, y, z, wide=0.34, high=1.0):
    """A window in a gable whose face lies at `x`: behind it somebody still keeps a light."""
    out = x + side * 0.03
    pane = np.array([(out, y + b, z + a) for a, b in ((-wide, 0), (wide, 0), (wide, high * 0.62), (wide * 0.55, high * 0.88), (0, high), (-wide * 0.55, high * 0.88), (-wide, high * 0.62))])
    fan = [(0, i + 1, i) if side > 0 else (0, i, i + 1) for i in range(1, len(pane) - 1)]
    m.add(pane, np.tile([side, 0, 0], (len(pane), 1)), fan, GLOW, SOUL * 0.30)
    m.rod([(out + side * 0.03, y, z), (out + side * 0.03, y + high, z)], 0.028, IRON, 5)
    m.rod([(out + side * 0.03, y + high * 0.5, z - wide), (out + side * 0.03, y + high * 0.5, z + wide)], 0.022, IRON, 5)
    lo, hi = sorted((x - side * 0.05, x + side * 0.12))
    for a in (-1, 1):
        m.block((lo, y - 0.02, z + a * (wide + 0.08) - 0.08), (hi, y + high * 0.66, z + a * (wide + 0.08) + 0.08), chip=0.1)
        m.beam((x + side * 0.035, y + high * 0.62, z + a * (wide + 0.08)), (x + side * 0.035, y + high + 0.14, z), 0.17, 0.16, ASHLAR)
    m.block((lo, y - 0.16, z - wide - 0.2), (hi + 0.02 if side > 0 else hi, y - 0.02, z + wide + 0.2), chip=0.1)


@piece("drowned_house", variants=3)
def drowned_house(m):
    """A roof that stands out of the lake; the water covers its eaves. Put on the lake's floor."""
    k = int(m.name[-1])
    long, wide, high = [(7.0, 6.0, 3.5), (5.4, 5.0, 3.0), (8.0, 5.6, 3.2)][k - 1]
    slate_roof(m, long, wide, high, [5, 3, 9][k - 1])
    # The gables of stone, stepped.
    for s in (-1, 1):
        rows = 7
        for i in range(rows):
            y0, y1 = high * i / rows - 0.05, high * (i + 1) / rows
            half = wide / 2 * (1 - i / rows) + 0.10
            if k == 3 and s > 0 and i > 2:
                break
            z = -half
            while z < half - 0.05:
                w = m.rng.uniform(0.6, 1.0)
                if half - z - w < 0.35:
                    w = half - z
                m.block((s * long / 2 - 0.20, y0, z), (s * long / 2 + 0.20, y1, z + w - 0.01), tilt=0.006, chip=0.15)
                z += w
    if k != 2:
        for s in (-1, 1) if k == 1 else (-1,):
            lit_window(m, s * (long / 2 + 0.20), s, high * 0.36, m.rng.uniform(-0.3, 0.3))
        x = [-1.6, 0, 1.4][k - 1]
        for i, (y0, y1) in enumerate(courses(m.rng, high + 1.5 - high * 0.45, 0.42, 0.40, 0.46)):
            m.block((x - 0.42, high * 0.45 + y0, -0.95), (x + 0.42, high * 0.45 + y1, -0.15), tilt=0.01, chip=0.2)
        y = high + 1.5
        m.block((x - 0.50, y, -1.03), (x + 0.50, y + 0.14, -0.07), chip=0.2)
    m.move(0, turn((1, 0, 0), [0.03, -0.05, 0.02][k - 1]) @ turn((0, 0, 1), [0.04, 0.06, -0.05][k - 1]))


@piece("drowned_spire", variants=2)
def drowned_spire(m):
    """The steeple of the drowned church, 10 m out of the lake; the second is broken off at its bells."""
    r = m.rng
    whole = m.name[-1] == "1"
    wide = 1.9
    for i, (y0, y1) in enumerate(courses(r, 3.0, 0.55, 0.50, 0.60)):
        for s in range(4):
            start = m.mark()
            z = -wide
            while z < wide - 0.05:
                w = r.uniform(0.7, 1.1)
                if wide - z - w < 0.4:
                    w = wide - z
                m.block((z, y0, wide - 0.45), (z + w - 0.01, y1, wide + (0.08 if i == 0 else 0)), tilt=0.004)
                z += w
            m.move(start, turn(UP, s * math.pi / 2))
    m.block((-wide - 0.14, 3.0, -wide - 0.14), (wide + 0.14, 3.20, wide + 0.14), chip=0)
    for s in range(4):
        start = m.mark()
        for x in (-wide + 0.28, 0.0, wide - 0.28):
            tall = 2.1 if whole or r.random() < 0.55 else r.uniform(0.4, 1.3)
            m.block((x - 0.24, 3.2, wide - 0.52), (x + 0.24, 3.2 + tall * 0.5, wide - 0.04), rough=0.008)
            m.block((x - 0.24, 3.2 + tall * 0.5, wide - 0.52), (x + 0.24, 3.2 + tall, wide - 0.04), rough=0.008, chip=0.2)
        if whole:
            for x in (-0.81, 0.81):
                line = lancet(x, 5.3, 1.16, 5, 0.9)
                m.sweep(np.column_stack([line, np.full(len(line), wide - 0.28)]), [(-0.22, -0.04), (0.22, -0.04), (0.22, 0.14), (-0.22, 0.14)], np.column_stack([-np.gradient(line[:, 1]), np.gradient(line[:, 0]), np.zeros(len(line))]), cap=False)
        m.move(start, turn(UP, s * math.pi / 2))
    m.beam((-wide + 0.3, 5.35, 0), (wide - 0.3, 5.35, 0), 0.18, 0.2)
    bell(m, 0.72, (0, 4.1, 0), 18)
    if whole:
        # What hangs in this bell is no clapper.
        turned(m, [(0.0, 3.30), (0.15, 3.46), (0.11, 3.74), (0.0, 4.10)], GLOW, 9, tint=SOUL * 0.5)
        m.block((-wide - 0.10, 6.30, -wide - 0.10), (wide + 0.10, 6.52, wide + 0.10), chip=0)
        base, tip = 6.52, 11.6
        torn = [tatters(m, 2, 0.9, 1.2, 0.2, 0.5) for _ in range(4)]
        for s in range(4):
            start = m.mark()
            side = math.hypot(tip - base, wide)
            solid = lambda u, v, t=torn[s]: np.maximum(np.maximum(np.abs(u) - (wide + 0.12) * (1 - v / side), -v), -t(u, v - side * 0.35))
            plate(m, solid, (-wide - 0.3, 0), (wide + 0.3, side), 0.3, lambda u, v: np.array([u, base + (tip - base) * v / side, (wide + 0.12) * (1 - v / side)]), SLATES, 0.8, 0.4)
            m.rod([(wide + 0.10, base, wide + 0.10), (0, tip, 0)], [0.07, 0.03], IRON, 5)
            m.move(start, turn(UP, s * math.pi / 2))
        m.rod([(0, tip - 0.1, 0), (0, tip + 1.3, 0)], [0.05, 0.02], IRON, 5)
        m.rod([(-0.32, tip + 0.85, 0), (0.32, tip + 0.85, 0)], 0.028, IRON, 5)
        m.rod(ring_path(0.18, 0, 13)[:, [0, 2, 1]] + (0, tip + 0.85, 0), 0.018, IRON, 4, cap=False)
    m.move(0, turn((0, 0, 1), 0.05) @ turn((1, 0, 0), -0.03))


def bolt(m, a, b):
    """A bolt as long as a man, from its feathers to its head."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    along = unit(b - a)
    side = unit(np.cross(along, UP + (0.01, 0, 0)))
    m.rod([a, b], 0.030, BARK, 6, 1.2)
    m.rod([b - along * 0.04, b + along * 0.05, b + along * 0.30], [0.05, 0.065, 0.004], IRON, 4, 1.1)
    for k in range(3):
        t = k / 3 * 2 * math.pi
        out = side * math.cos(t) + np.cross(along, side) * math.sin(t)
        for s in (1, -1):
            q = np.array([a + along * 0.08, a + along * 0.42, a + along * 0.34 + out * 0.10, a + along * 0.02 + out * 0.10])
            panel(m, q[::s], CLOTH, np.array([0.70, 0.22, 0.16]))


@piece("ballista", variants=2)
def ballista(m):
    """The bow of the rampart, as wide as two men are tall; it shoots to the front. The second has
    been overrun: one arm is off, the string hangs."""
    whole = m.name[-1] == "1"
    rope = np.array([0.72, 0.60, 0.40])
    # A cross of sleepers, a post, four struts.
    for a, b in (((-0.95, 0.10, 0.1), (0.95, 0.10, 0.1)), ((0, 0.11, -1.15), (0, 0.11, 1.15))):
        m.beam(a, b, 0.24, 0.20)
    m.beam((0, 0.2, 0), (0, 1.08, 0), 0.26, 0.26)
    for x, z in ((0.78, 0.1), (-0.78, 0.1), (0, 0.95), (0, -0.95)):
        m.beam((x, 0.18, z), (x * 0.16, 0.86, z * 0.16), 0.11, 0.12)
    for y in (0.34, 0.98):
        m.beam((-0.15, y, 0), (0.15, y, 0), 0.31, 0.05, IRON, 0.008)
    start = m.mark()
    # The stock with its groove, a claw, a winch with spokes.
    m.beam((0, 0, -1.75), (0, 0, 1.35), 0.24, 0.20)
    for s in (-1, 1):
        m.beam((s * 0.075, 0.13, -1.2), (s * 0.075, 0.13, 1.30), 0.06, 0.07)
        m.beam((s * 0.17, 0.02, -1.62), (s * 0.17, 0.30, -1.62), 0.05, 0.16)
    m.rod([(-0.44, 0.22, -1.62), (0.44, 0.22, -1.62)], 0.060, BARK, 8, 1.1)
    for s in (-1, 1):
        for k in range(4):
            a = k * math.pi / 2 + 0.5
            m.rod([(s * 0.40, 0.22, -1.62), (s * 0.40, 0.22 + math.sin(a) * 0.40, -1.62 + math.cos(a) * 0.40)], 0.020, BARK, 5, 1.1)
    m.beam((-0.12, 0.16, -0.62), (0.12, 0.16, -0.62), 0.16, 0.12, IRON, 0.02)
    m.rod([(0, 0.20, -1.58), (0, 0.18, -0.66)], 0.016, CLOTH, 5, rope)
    # The frame in which two twisted ropes hold the arms.
    for y in (-0.30, 0.50):
        m.beam((-0.92, y, 1.02), (0.92, y, 1.02), 0.30, 0.12)
        for s in (-1, 1):
            m.beam((s * 0.34, y + 0.075, 1.02), (s * 0.90, y + 0.075, 1.02), 0.32, 0.03, IRON, 0.006)
            m.rod([(s * 0.62, y - 0.10, 1.02), (s * 0.62, y + 0.12, 1.02)], 0.13, BRONZE, 10, GREEN)
    for x in (-0.86, -0.36, 0.36, 0.86):
        m.beam((x, -0.26, 1.02), (x, 0.46, 1.02), 0.09, 0.22)
    for s in (-1, 1):
        for k in range(5):
            a = k / 5 * 2 * math.pi
            line = [(s * 0.62 + math.cos(a + t * 2.4) * 0.065, -0.24 + 0.68 * t, 1.02 + math.sin(a + t * 2.4) * 0.065) for t in np.linspace(0, 1, 6)]
            m.rod(line, 0.034, CLOTH, 5, rope, cap=False)
    tips = {}
    for s in (-1, 1):
        if s > 0 and not whole:
            m.rod([(0.56, 0.10, 1.02), (0.80, 0.10, 0.94), (0.98, 0.12, 0.90)], [0.060, 0.065, 0.040], BARK, 7, 1.15)
            continue
        tip = np.array([s * (1.78 if whole else 1.86), 0.12, 0.22 if whole else 0.72])
        m.rod([(s * 0.52, 0.10, 1.06), (s * 1.10, 0.11, 0.86 if whole else 0.98), tip], [0.066, 0.058, 0.034], BARK, 7, 1.15)
        m.rod([tip - (s * 0.10, 0, -0.03), tip + (s * 0.02, 0, 0)], 0.045, IRON, 6)
        tips[s] = tip
    if whole:
        claw = np.array([0, 0.19, -0.55])
        m.rod([tips[-1], claw + (-0.05, 0, 0), claw + (0.05, 0, 0), tips[1]], 0.014, CLOTH, 5, rope, cap=False)
        bolt(m, (0, 0.20, -0.52), (0, 0.20, 1.42))
    m.move(start, turn((1, 0, 0), math.radians(-7 if whole else 9)) @ turn((0, 0, 1), 0 if whole else -0.10), (0, 1.26, 0))
    if not whole:
        m.rod([(-1.86, 1.02, 0.62), (-1.80, 0.40, 0.50), (-1.45, 0.05, 0.40), (-0.8, 0.03, 0.75), (-0.35, 0.03, 0.62)], 0.014, CLOTH, 5, rope, cap=False)
        m.rod([(0.95, 0.06, 1.35), (1.60, 0.05, 1.05), (2.05, 0.05, 0.70)], [0.062, 0.055, 0.034], BARK, 7, 1.15)
        bolt(m, (0.9, 0.04, -0.9), (1.5, 0.04, 0.9))
    for x in (-1.28, -1.12) if whole else (-1.3,):
        bolt(m, (x, 0.04, -1.0), (x + 0.1, 0.05, 0.75))


def hull_of(m, long, beam_, deep, keep=1.0):
    """A clinker boat, its bow to +x."""
    r = m.rng
    n, rows = 15, 6
    t = np.linspace(-1, 1, n)
    half = beam_ / 2 * (1 - np.abs(t) ** 2.6 * np.where(t > 0, 1.0, 0.72))
    sheer = deep * (1 + 0.28 * t**2)
    keel = 0.04 + 0.10 * np.abs(t) ** 3 * deep
    point = lambda i, v, s, off=0.0: np.array([t[i] * long / 2 * (1 - 0.06 * (1 - v)), keel[i] + (sheer[i] - keel[i]) * v**1.25, s * (half[i] * math.sin(min(v * 1.15, 1) * math.pi / 2) ** 0.8 + off)])
    for s in (-1, 1):
        for row in range(rows):
            lo, hi = row / rows, (row + 1) / rows
            first, last = 0, n - 1
            if r.random() > keep:
                first, last = (0, r.integers(3, n - 5)) if r.random() < 0.5 else (r.integers(5, n - 4), n - 1)
            ids = range(first, last + 1)
            p = np.array([[point(i, lo, s, 0.012), point(i, hi, s, 0.0 if row == rows - 1 else -0.004)] for i in ids]).reshape(-1, 3)
            k = len(p) // 2
            f = np.array([q for i in range(k - 1) for q in ((2 * i, 2 * i + 1, 2 * i + 3), (2 * i, 2 * i + 3, 2 * i + 2))])
            nrm = np.zeros_like(p)
            face = np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]])
            for c in range(3):
                np.add.at(nrm, f[:, c], face)
            if nrm[len(nrm) // 2][2] * s < 0:
                nrm, f = -nrm, f[:, ::-1]
            uv = np.array([(p[i][0], 0.24 * (i % 2) + row * 0.31) for i in range(len(p))])
            tone = m.tone(0.10) * 0.72
            m.add(p, nrm, f, PLANKS, tone, uv=uv)
            m.add(p - unit(nrm) * 0.022, -nrm, f[:, ::-1], PLANKS, tone * 0.7, uv=uv)
    for i in range(2, n - 2, 2):
        line = [point(i, v, s, -0.03) for s, vs in ((-1, (1.0, 0.6, 0.25, 0.02)), (1, (0.02, 0.25, 0.6, 1.0))) for v in vs]
        m.rod(np.array(line), 0.028, PLANKS, 5, 0.62)
    m.rod(np.array([(t[i] * long / 2, keel[i] - 0.02, 0) for i in range(n)]), 0.04, PLANKS, 5, 0.6)
    for end in (0, n - 1):
        m.rod(np.array([point(end, 0.0, 1), point(end, 0.5, 0), point(end, 1.0, 0) + UP * 0.16]), 0.045, PLANKS, 6, 0.62)
    for s in (-1, 1):
        if keep == 1.0:
            m.rod(np.array([point(i, 1.0, s, 0.01) for i in range(n)]), 0.030, PLANKS, 5, 0.66)
    for i in (4, 9) if keep == 1.0 else (9,):
        a, b = point(i, 0.72, -1, -0.02), point(i, 0.72, 1, -0.02)
        m.beam(a, b, 0.22, 0.04, PLANKS, 0.01, 0.7)


@piece("boat", variants=2)
def boat(m):
    """A ferryman's boat, 4.6 m; the second has rotted down to its ribs."""
    if m.name[-1] == "1":
        hull_of(m, 4.6, 1.5, 0.62)
        m.rod([(-1.6, 0.52, 0.5), (0.4, 0.62, 0.35), (1.7, 0.72, 0.62)], [0.022, 0.022, 0.03], PLANKS, 5, 0.8)
        m.move(0, turn((1, 0, 0), 0.10))
    else:
        hull_of(m, 5.0, 1.6, 0.66, 0.35)
        m.move(0, turn((1, 0, 0), -0.42), (0, 0.10, 0))


@piece("mooring", variants=2)
def mooring(m):
    """Posts for boats, black with water, a rope still around them."""
    r = m.rng
    for i in range(3 if m.name[-1] == "1" else 2):
        a = i * 2.2 + 0.5
        at = np.array([0.28 * math.cos(a), 0, 0.28 * math.sin(a)]) * (1 if m.name[-1] == "1" else 0.7)
        top = r.uniform(1.0, 1.7)
        lean = np.array([r.normal(0, 0.10), 0, r.normal(0, 0.10)])
        m.rod([at - UP * 1.2, at + UP * 0.2 + lean * 0.4, at + UP * top + lean], [0.15, 0.145, 0.12], BARK, 8, 0.8)
    for y in (0.62, 0.68, 0.74):
        m.rod(ring_path(0.44 if m.name[-1] == "1" else 0.34, y, 15), 0.026, CLOTH, 5, np.array([0.45, 0.38, 0.28]), cap=False)
    m.rod([(0.42, 0.68, 0.0), (0.75, 0.25, 0.3), (1.25, 0.03, 0.4), (1.9, 0.02, 0.2)], 0.024, CLOTH, 5, np.array([0.45, 0.38, 0.28]))


@piece("great_chain", variants=2)
def great_chain(m):
    """Links as long as an arm: the first lies on the ground, 4 m of it; the second climbs out of a ring in the stone."""
    def link(at, along, roll):
        side = unit(np.cross(along, UP if abs(along[1]) < 0.9 else (1.0, 0, 0)))
        lift = np.cross(side, along)
        side = side * math.cos(roll) + lift * math.sin(roll)
        t = np.linspace(0, 2 * math.pi, 13)
        line = at + along * (np.sign(np.cos(t)) * 0.11 + np.cos(t) * 0.16)[:, None] + side * (np.sin(t) * 0.15)[:, None]
        m.rod(line, 0.052, IRON, 6, 0.85, cap=False)

    if m.name[-1] == "1":
        r = m.rng
        x = -2.0
        i = 0
        while x < 2.0:
            z = 0.16 * math.sin(x * 1.7)
            along = unit(np.array([1.0, 0, 0.16 * 1.7 * math.cos(x * 1.7)]))
            link(np.array([x, 0.08 if i % 2 else 0.15, z]), along, 0.15 if i % 2 else 1.35)
            x += 0.42
            i += 1
    else:
        m.block((-0.55, 0, -0.55), (0.55, 0.32, 0.55), chip=0.2)
        m.rod(ring_path(0.24, 0, 17)[:, [0, 2, 1]] + (0, 0.42, 0), 0.065, IRON, 7, 0.85, cap=False)
        along = unit(np.array([0.62, 0.78, 0.0]))
        for i in range(24):
            link(np.array([0.10, 0.62, 0]) + along * 0.42 * i, along, 0.0 if i % 2 else math.pi / 2)


@piece("round_edge", variants=1)
def round_edge(m):
    """A twelfth of the kerb around a round of 11 m; its middle lies at x = -11."""
    for i in range(5):
        a, b = math.radians(-15 + i * 6 + 0.12), math.radians(-15 + (i + 1) * 6 - 0.12)
        high = 0.13 + m.rng.normal(0, 0.008)
        m.hexa([((11.35 if x > 0 else 10.75) * math.cos(b if z > 0 else a) - 11, high if y > 0 else -0.2, (11.35 if x > 0 else 10.75) * math.sin(b if z > 0 else a)) for x, y, z in CORNERS], rough=0.008, chip=0.2)
