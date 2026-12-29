"""Shapes for the bronze of the interface: mouldings, rays, medallions, letters nobody can read.

Lengths are pixels of the design, x to the right, y up, z towards the eye. `m` is a `Mesh` of
the world's kit (`tools/blender/kit/shapes.py`).
"""

import math
import sys
from pathlib import Path

import numpy as np
from mathutils.geometry import tessellate_polygon

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "blender/kit"))
from shapes import BRONZE, GOLD, IRON, lancet, unit  # noqa: E402

FRONT = np.array([0.0, 0.0, 1.0])


def circle(x, y, r, sides=96):
    a = np.arange(sides) / sides * 2 * math.pi
    return np.column_stack([x + r * np.cos(a), y + r * np.sin(a)])


def box(x0, y0, x1, y1, cut=0.0):
    """A rectangle with cut corners, counter-clockwise."""
    if not cut:
        return np.array([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], float)
    c = cut
    return np.array([(x0 + c, y0), (x1 - c, y0), (x1, y0 + c), (x1, y1 - c), (x1 - c, y1), (x0 + c, y1), (x0, y1 - c), (x0, y0 + c)], float)


def lozenge(x, y, w, h):
    return np.array([(x, y - h / 2), (x + w / 2, y), (x, y + h / 2), (x - w / 2, y)], float)


def ship(x, y0, spring, wide, sharp=1.0, count=9):
    """A closed pointed arch standing on y0."""
    return np.vstack([[(x - wide / 2, y0), (x + wide / 2, y0)], lancet(x, spring, wide, count, sharp)[::-1]])


def inset(o, by):
    """The outline moved outwards by `by` pixels (inwards when negative), corners mitred."""
    e = np.roll(o, -1, 0) - o
    n = unit(np.column_stack([e[:, 1], -e[:, 0]]))
    before = np.roll(n, 1, 0)
    return o + by * (n + before) / np.maximum(1 + (n * before).sum(1, keepdims=True), 0.35)


def flat(m, o, z, mat, tint=1.0):
    """Fills an outline of any shape."""
    p = np.column_stack([o, np.full(len(o), z)])
    f = np.array(tessellate_polygon([[tuple(v) for v in p]]))
    a, b, c = p[f[:, 0]], p[f[:, 1]], p[f[:, 2]]
    back = np.cross(b - a, c - a)[:, 2] < 0
    f[back] = f[back][:, ::-1]
    m.add(p, np.tile(FRONT, (len(p), 1)), f, mat, tint)


def follow(m, o, profile, mat, tint=1.0, hard=0.8):
    """A moulding along an outline: rows of (pixels outwards, height)."""
    loops = [np.column_stack([inset(o, u), np.full(len(o), z)]) for u, z in profile]
    m.rings(loops, mat, tint, cap=False, hard=hard)


def turned(m, x, y, profile, mat, tint=1.0, sides=96, hard=0.8):
    """Turned work that looks at the eye: rows of (radius, height)."""
    a = np.arange(sides) / sides * 2 * math.pi
    loops = [np.column_stack([x + max(r, 1e-3) * np.cos(a), y + max(r, 1e-3) * np.sin(a), np.full(sides, z)]) for r, z in profile]
    m.rings(loops, mat, tint, cap=False, hard=hard)


def stud(m, x, y, z, r, mat=GOLD, tint=1.0, sides=12, high=0.75):
    turned(m, x, y, [(r, z), (r * 0.92, z + r * high * 0.5), (r * 0.6, z + r * high * 0.88), (0, z + r * high)], mat, tint, sides, 0.3)


def wire(m, points, radius, mat=BRONZE, tint=1.0, sides=8, cap=True):
    """A round bar along points in x, y or x, y, z."""
    p = np.asarray(points, float)
    if p.shape[1] == 2:
        p = np.column_stack([p, np.zeros(len(p))])
    m.rod(p, radius, mat, sides, tint, cap)


def curve(points, count=16):
    """A smooth line through points (Catmull-Rom)."""
    p = np.asarray(points, float)
    q = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    out = []
    for i in range(1, len(q) - 2):
        t = np.linspace(0, 1, count, endpoint=i == len(q) - 3)[:, None]
        a, b, c, d = q[i - 1 : i + 3]
        out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
    return np.vstack(out)


def around(x, y, angle, r):
    a = math.radians(angle)
    return np.array([x + r * math.cos(a), y + r * math.sin(a)])


def spun(m, x, y, angle, build, *args, **named):
    """Builds something that points up and turns it to `angle` around x, y."""
    start = m.mark()
    build(m, *args, **named)
    a = math.radians(angle - 90)
    m.move(start, np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1]]), (x, y, 0))


def blade(m, r0, r1, wide, z, mat=BRONZE, tint=1.0, high=None, wave=0.0, base=0.45):
    """A ray from r0 to r1 along +y with a sharp ridge, widest near its foot."""
    n = 11
    t = np.linspace(0, 1, n)
    half = wide / 2 * np.interp(t, [0, 0.18, 1], [base, 1, 0.02])
    mid = np.column_stack([wave * wide * np.sin(t * 2 * np.pi) * (1 - t * 0.4), r0 + (r1 - r0) * t])
    lift = (wide * 0.55 if high is None else high) * np.interp(t, [0, 0.18, 1], [0.7, 1, 0.15])
    ridge = np.column_stack([mid, z + lift])
    for s in (-1, 1):
        edge = np.column_stack([mid + np.column_stack([s * half, np.zeros(n)]), np.full(n, z - 1.0)])
        p = np.vstack([ridge, edge])
        f = np.array([q for i in range(n - 1) for q in ((i, n + i, n + 1 + i), (i, n + 1 + i, i + 1))])
        c = np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]])
        f[c[:, 2] < 0] = f[c[:, 2] < 0][:, ::-1]
        slope = max(float(lift.max()), 0.3) / max(wide / 2, 0.3)
        m.add(p, np.tile(unit(np.array([s * slope, 0.0, 1.0])), (2 * n, 1)), f, mat, tint)


def medallion(m, x, y, r, z, mat=BRONZE, tint=1.0, eye=GOLD):
    turned(m, x, y, [(r, z - 6), (r, z + r * 0.22), (r * 0.9, z + r * 0.42), (r * 0.74, z + r * 0.46), (r * 0.62, z + r * 0.30)], mat, tint, 32)
    turned(m, x, y, [(r * 0.62, z + r * 0.30), (r * 0.5, z + r * 0.22), (0, z + r * 0.22)], IRON, 0.6, 24)
    stud(m, x, y, z + r * 0.2, r * 0.34, eye, 1.0, 14, 0.9)


def talon(m, x, y, angle, ring_at, tip, size=1.0, z=9.0):
    """What holds the glass: a medallion on the ring, a long ray over the glass and a short one outwards."""
    spun(m, x, y, angle, blade, ring_at + 3 * size, ring_at + 15 * size, 9 * size, z - 4)
    spun(m, x, y, angle, blade, ring_at - 2 * size, tip, 10.5 * size, z - 1, high=6.5 * size)
    for q in (-1, 1):
        at = around(x, y, angle, ring_at - 2 * size)
        spun(m, *at, angle + 180 + q * 40, blade, 0, 13 * size, 6 * size, z - 3)
    medallion(m, *around(x, y, angle, ring_at), 6.6 * size, z)


GRID = [(x, y) for y in range(4) for x in range(3)]
STROKES = [(0, 9), (1, 10), (2, 11), (0, 4), (4, 8), (3, 7), (7, 11), (9, 7), (2, 4), (6, 10), (10, 8), (0, 2), (9, 11), (3, 5)]


def runes(m, x, y, radius, high, count, z, mat=GOLD, tint=0.8, turn=0.0, skip=()):
    """Letters nobody can read around a ring."""
    r = np.random.default_rng(int(radius * 7 + x) % 9973)
    for i in range(count):
        a = turn + 360 * (i + 0.5) / count
        if any(abs((a - q + 180) % 360 - 180) < d for q, d in skip):
            continue
        a = math.radians(a)
        out, along = np.array([math.cos(a), math.sin(a)]), np.array([math.sin(a), -math.cos(a)])
        for k in r.choice(len(STROKES), r.integers(2, 5), replace=False):
            ends = [np.array([x, y]) + out * (radius + (GRID[j][1] / 3 - 0.5) * high) + along * (GRID[j][0] / 2 - 0.5) * high * 0.6 for j in STROKES[k]]
            wire(m, [(*ends[0], z), (*ends[1], z)], high * 0.075, mat, tint, 5)


def ticks(m, x, y, r0, r1, count, z, thick=0.5, mat=BRONZE, tint=1.0, every=0):
    for i in range(count):
        a = 360 * i / count
        long = every and i % every == 0
        wire(m, [(*around(x, y, a, r0), z), (*around(x, y, a, r1 if not long else r1 + (r1 - r0) * 0.7), z)], thick * (1.5 if long else 1), GOLD if long else mat, tint, 5)


def blind_arch(m, x, y0, spring, wide, z, thick=1.5, mat=BRONZE, tint=1.0, sharp=1.0):
    """The outline of a pointed window laid on a plate, a trefoil in its head."""
    top = lancet(x, spring, wide, 7, sharp)
    line = np.vstack([[(x - wide / 2, y0)], top, [(x + wide / 2, y0)]])
    wire(m, np.column_stack([line, np.full(len(line), z)]), thick, mat, tint, 7)


def rune_line(m, start, end, high, count, z, mat=GOLD, tint=0.7, seed=1):
    """Letters nobody can read along a straight channel."""
    start, end = np.array(start, float), np.array(end, float)
    along = unit(end - start)
    out = np.array([-along[1], along[0]])
    r = np.random.default_rng(seed)
    for i in range(count):
        mid = start + (end - start) * (i + 0.5) / count
        for k in r.choice(len(STROKES), r.integers(2, 5), replace=False):
            ends = [mid + out * (GRID[j][1] / 3 - 0.5) * high + along * (GRID[j][0] / 2 - 0.5) * high * 0.6 for j in STROKES[k]]
            wire(m, [(*ends[0], z), (*ends[1], z)], high * 0.075, mat, tint, 5)


def plate(m, o, z, mat=IRON, tint=1.0):
    follow(m, o, [(0, -8), (0, z)], mat, tint)
    flat(m, o, z, mat, tint)
