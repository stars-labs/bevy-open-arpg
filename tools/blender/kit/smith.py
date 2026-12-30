"""What a smith and a cobbler make: hollow bodies, bent plates, rims, rivets, the setting of
stones, and shoes.

Shared by the pieces that are worn (`worn.py`) and by the pictures of things
(`tools/ui/things.py`), so that what lies in the bag is what shows on the body.
"""

import math

import numpy as np

from shapes import BRONZE, CLOTH, GLOW, GOLD, IRON

X, Y, Z = np.eye(3)

EMBER = np.array([1.15, 0.30, 0.035])
SOUL = np.array([0.05, 0.68, 0.56])
STORM = np.array([0.22, 0.40, 1.35])
HOLY = np.array([1.05, 0.60, 0.17])
BLOOD = np.array([1.05, 0.05, 0.03])
ECHO = np.array([0.46, 0.15, 1.05])
LEATHER = np.array([0.115, 0.060, 0.034])
STRAP = np.array([0.055, 0.031, 0.020])
WRAP = np.array([0.27, 0.225, 0.165])
RUST = np.array([1.5, 0.95, 0.70])


def bent(wide, deep, square=2.4, count=44, front=0.0, ridge=0.0):
    """A flattened circle around y: half width, half depth; `front` pushes the front out,
    `ridge` breaks it to an edge down the middle."""
    a = np.arange(count) / count * 2 * math.pi
    s, c = np.sin(a), np.cos(a)
    x = np.sign(s) * np.abs(s) ** (2 / square) * wide
    z = np.sign(c) * np.abs(c) ** (2 / square) * deep
    z += np.where(c > 0, front * c + ridge * np.exp(-((x / (wide * 0.22)) ** 2)), 0)
    return np.column_stack([x, z])


def shell(m, rows, mat, tint=1.0, **k):
    """A hollow body: rows of (height, half width, half depth, front, ridge)."""
    loops = []
    for y, wide, deep, *more in rows:
        front, ridge = (*more, 0.0, 0.0)[:2]
        o = bent(wide, deep, front=front, ridge=ridge, **k)
        loops.append(np.column_stack([o[:, 0], np.full(len(o), y), o[:, 1]]))
    m.rings(loops, mat, tint, cap=False, hard=0.75)


def rim(m, y, wide, deep, r, mat=BRONZE, tint=1.0, front=0.0, ridge=0.0, dip=0.0):
    o = bent(wide, deep, count=56, front=front, ridge=ridge)
    o = np.vstack([o, o[:1]])
    m.rod(np.column_stack([o[:, 0], y - dip * np.maximum(o[:, 1] / max(deep, 1e-6), 0), o[:, 1]]), r, mat, 7, tint, cap=False)


def plate(m, rows, a0, a1, thick, mat, tint=1.0, count=18, edge=None):
    """A bent plate that covers the angles a0..a1 (degrees, 0 = front, 90 = right).
    Rows of (height, radius sideways, radius to the front, shift to the front)."""
    a = np.radians(np.linspace(a0, a1, count))
    loops = []
    for y, rx, rz, *more in rows:
        dz = more[0] if more else 0.0
        out = np.column_stack([rx * np.sin(a), np.full(count, y), rz * np.cos(a) + dz])
        inn = np.column_stack([(rx - thick) * np.sin(a[::-1]), np.full(count, y), (rz - thick) * np.cos(a[::-1]) + dz])
        loops.append(np.vstack([out, inn]))
    if rows[0][0] > rows[-1][0]:
        loops = loops[::-1]
    m.rings(loops, mat, tint, cap=True, hard=0.7)
    if edge:
        kind, r, *shade = edge
        for i in (0, -1):
            m.rod(loops[i][:count], r, kind, 6, *(shade or [1.0]))


def bead(m, at, r, mat=GOLD, tint=1.0, sides=9, rows=7):
    t = np.linspace(-1, 1, rows) * math.pi / 2
    m.lathe([(max(r * math.cos(v), 1e-4), r * math.sin(v)) for v in t], mat, sides, at, tint=tint, cap=False)


def gem(m, at, r, tint, tall=1.0, sides=8):
    """A cut stone that is lit from within and looks to the front."""
    start = m.mark()
    a = np.arange(sides) / sides * 2 * math.pi + math.pi / sides
    loops = [np.column_stack([k * r * np.cos(a), k * r * tall * np.sin(a), np.full(sides, z * r)]) for k, z in ((1.0, 0.0), (0.92, 0.22), (0.55, 0.48), (0.001, 0.5))]
    m.rings(loops, GLOW, tint, cap=False, hard=0.999)
    m.move(start, offset=at)


def bezel(m, at, r, mat=GOLD, tint=1.0, thick=0.22, sides=28):
    """The setting of a stone."""
    a = np.arange(sides) / sides * 2 * math.pi
    start = m.mark()
    loops = [np.column_stack([k * r * np.cos(a), k * r * np.sin(a), np.full(sides, z * r)]) for k, z in ((1 + thick, -0.35), (1 + thick, 0.12), (1 + thick * 0.6, 0.30), (1.0, 0.24), (0.97, 0.0))]
    m.rings(loops, mat, tint, cap=False, hard=0.75)
    m.move(start, offset=at)


def crack(m, points, r, tint):
    m.rod(np.asarray(points, float), np.concatenate([[r * 0.5], np.full(len(points) - 2, r), [r * 0.25]]), GLOW, 5, tint)


def band(m, r, high, mat, tint, edge=BRONZE, thick=0.012, deep=1.12):
    """A circlet around the head, open above and below."""
    rows = [(0, r, r * deep), (high * 0.5, r + 0.004, r * deep + 0.004), (high, r, r * deep)]
    shell(m, rows, mat, tint, square=2.05, count=56)
    shell(m, [(y, w - thick, d - thick) for y, w, d in rows[::-1]], mat, 0.5, square=2.05, count=56)
    for y in (0.0, high):
        rim(m, y, r - thick / 2, r * deep - thick / 2, thick * 0.62, edge)


def great_helm(m, tint, trim, eyes=None, shade=1.0):
    """A closed helm: skull, brow band, visor with a slit, a cross of trim, breaths."""
    deep = [(-0.150, 0.100, 0.115, 0.016, 0.022), (-0.105, 0.110, 0.125, 0.017, 0.022), (-0.060, 0.117, 0.132, 0.016, 0.018), (0.004, 0.121, 0.137, 0.014, 0.016)]
    shell(m, deep, IRON, tint, count=52)
    shell(m, [(0.034, 0.122, 0.138, 0.014, 0.014), (0.080, 0.118, 0.134, 0.010, 0.010), (0.125, 0.100, 0.116, 0.004, 0.006), (0.158, 0.070, 0.082, 0, 0.003), (0.176, 0.034, 0.040), (0.181, 0.001, 0.001)], IRON, tint, count=52)
    shell(m, [(-0.02, 0.112, 0.126, 0.012, 0.01), (0.06, 0.112, 0.126, 0.012, 0.01)], GLOW if eyes is not None else IRON, 0.02 if eyes is None else eyes, count=40)
    # The slit is closed again at the sides and behind.
    plate(m, [(0.000, 0.1225, 0.1385), (0.038, 0.1225, 0.1385)], 62, 298, 0.012, IRON, tint, 30)
    rim(m, 0.000, 0.121, 0.137, 0.0052, trim, front=0.014, ridge=0.016)
    rim(m, 0.036, 0.122, 0.138, 0.0058, trim, front=0.014, ridge=0.014)
    rim(m, -0.150, 0.100, 0.115, 0.0080, trim, front=0.016, ridge=0.022)
    m.rod(np.array([(0, y, z) for y, z in ((-0.148, 0.154), (-0.105, 0.165), (-0.06, 0.167), (0.02, 0.170), (0.08, 0.158), (0.125, 0.128), (0.158, 0.088), (0.180, 0.03))]), [0.010, 0.011, 0.011, 0.012, 0.010, 0.009, 0.008, 0.007], trim, 8)
    for s in (-1, 1):
        for i in range(3):
            for k in range(3 - i):
                a = math.radians(s * (17 + 9.5 * k + 4.5 * i))
                bead(m, (math.sin(a) * 0.119, -0.046 - 0.024 * i, math.cos(a) * 0.136 + 0.012), 0.0062, IRON, 0.05)
        for k in range(5):
            a = math.radians(s * (26 + 17 * k))
            bead(m, (math.sin(a) * 0.126, 0.052, math.cos(a) * 0.142 + 0.008 * max(math.cos(a), 0)), 0.0056, trim)


def cuff(m, mat, tint, trim, laps=3):
    """Flares towards the elbow."""
    shell(m, [(-0.060, 0.070, 0.062), (0.010, 0.056, 0.049), (0.080, 0.043, 0.036), (0.115, 0.039, 0.030)], mat, tint, square=2.1, count=40)
    shell(m, [(0.02, 0.050, 0.043), (-0.058, 0.064, 0.056)], IRON, 0.06, square=2.1, count=30)
    rim(m, -0.060, 0.070, 0.062, 0.0075, trim)
    for i in range(laps):
        y = 0.082 + 0.018 * i
        k = 1 + 0.03 * (laps - i)
        shell(m, [(y, 0.041 * k, 0.033 * k), (y + 0.020, 0.0385 * k, 0.0305 * k)], mat, tint, square=2.2, count=36)
        rim(m, y, 0.041 * k, 0.033 * k, 0.0030, trim)


# ---- shoulders: the joint is the origin, +x away from the body, the arm hangs down

# From the neck over the shoulder and down the arm: the foot of an arch (x, y), the way it
# leans (degrees from +x upwards), how high it is, and half its width.
SHOULDER = np.array([(-0.038, -0.004, 96, 0.078, 0.080), (-0.020, -0.005, 88, 0.089, 0.096), (-0.004, -0.007, 72, 0.098, 0.107),
                     (0.002, -0.010, 52, 0.104, 0.112), (0.003, -0.016, 32, 0.107, 0.113), (0.001, -0.030, 14, 0.107, 0.111),
                     (0.0, -0.058, 4, 0.104, 0.106), (0.0, -0.092, 0, 0.100, 0.100), (0.0, -0.128, 0, 0.096, 0.094),
                     (0.0, -0.164, 0, 0.092, 0.088), (0.0, -0.200, 0, 0.089, 0.083)])


def over(s, a, out=0.0):
    """The shell over a shoulder: at place `s` of that list, at the angles `a` from the back
    over the middle to the front. The points, and the ways out of it."""
    s, a = np.broadcast_arrays(np.atleast_1d(np.asarray(s, float)), np.atleast_1d(np.asarray(a, float)))
    x, y, lean, high, wide = (np.interp(s, np.arange(len(SHOULDER)), SHOULDER[:, k]) for k in range(5))
    lean = np.radians(lean)
    way = np.column_stack([np.cos(a) * np.cos(lean), np.cos(a) * np.sin(lean), np.sin(a)])
    return np.column_stack([x, y, 0 * x]) + way * np.column_stack([high + out, high + out, wide + out]), way


def spaulder(m, s0, s1, mat, tint, trim, out=0.0, lap=0.009, point=0.0, keel=0.0, wide=84, thick=0.006, dent=0.0):
    """A plate over the shoulder between two places. Its lower edge stands off by `lap` and
    runs to a `point` in the middle, where a `keel` breaks the plate. Gives the lower edge."""
    a = np.radians(np.linspace(-wide, wide, 25))
    ridge = keel * np.exp(-((a / 0.15) ** 2))
    rows = max(int((s1 - s0) * 1.8), 3) + 1
    beaten = dent * m.rng.normal(0, 1, (rows, len(a)))
    outer, inner = [], []
    for t, blow in zip(np.linspace(0, 1, rows), beaten):
        s = s0 + (s1 - s0 + point * np.cos(a) ** 8) * t
        off = out + lap * t**2 + ridge + blow
        outer.append(over(s, a, off)[0])
        inner.append(over(s, a, off - thick)[0])
    m.rings([np.vstack([o, i[::-1]]) for o, i in zip(outer, inner)], mat, tint, cap=False, hard=0.55)
    middle = (np.array(outer) + np.array(inner)) / 2
    for edge in (middle[0], middle[-1], middle[:, 0], middle[:, -1]):
        m.rod(edge, 0.0046, trim, 5)
    return outer[-1]


def rivets(m, places, r=0.0062, mat=BRONZE, tint=1.0, out=0.004):
    """Heads of rivets on the shell of a shoulder: (place, angle in degrees)."""
    for s, a in places:
        bead(m, over(s, math.radians(a), out)[0][0], r, mat, tint, 6, 4)


def strap(m, y, wide, deep, tint=STRAP, high=0.024):
    """A leather strap around the arm, with its buckle on the outside."""
    shell(m, [(y - high / 2, wide - 0.002, deep - 0.002), (y - high / 2, wide + 0.003, deep + 0.003), (y + high / 2, wide + 0.003, deep + 0.003), (y + high / 2, wide - 0.002, deep - 0.002)], CLOTH, tint, square=2.05, count=24)
    for z in (-0.013, 0.013):
        m.rod(np.array([(wide + 0.004, y - high * 0.62, z), (wide + 0.004, y + high * 0.62, z)]), 0.0032, BRONZE, 5)
    for k in (-0.62, 0.62):
        m.rod(np.array([(wide + 0.004, y + high * k, -0.013), (wide + 0.004, y + high * k, 0.013)]), 0.0032, BRONZE, 5)


# ---- shoes: on y = 0, the toe towards +z, the ankle over z = 0

# From the heel to the tip: place, half width and height of the upper.
LAST = np.array([(-0.092, 0.020, 0.062), (-0.086, 0.037, 0.098), (-0.058, 0.049, 0.128), (-0.010, 0.051, 0.138), (0.040, 0.052, 0.112),
                 (0.090, 0.057, 0.086), (0.135, 0.060, 0.072), (0.175, 0.055, 0.061), (0.205, 0.039, 0.049), (0.222, 0.014, 0.036)])
# Where the foot bends, and how high the joint lies there; the ankle is as high as this.
BALL = (0.130, 0.030)
ANKLE = 0.110


def _heel(z):
    """How high the sole stands: a heel lifts its back."""
    return np.interp(z, (-0.03, 0.06), (0.014, 0.0))


def _across(z, a, out):
    """The upper at place z, at angles from +x over the top; `out` stands off from it."""
    w, top = (np.interp(z, LAST[:, 0], LAST[:, k]) + out for k in (1, 2))
    low = _heel(z) + 0.008
    mid = low + (top - low) * 0.36
    c, s = np.cos(a), np.sin(a)
    y = np.where(s > 0, mid + np.abs(s) ** 0.9 * (top - mid), mid - np.abs(s) ** 0.55 * (mid - low))
    return np.column_stack([np.sign(c) * np.abs(c) ** 0.8 * w, y, np.full(len(a), z)])


def upper(m, z0, z1, mat, tint, out=0.0, count=24):
    """The leather of a shoe between two places."""
    a = np.arange(count) / count * 2 * math.pi
    loops = [_across(z, a, out) for z in (z0, *(z for z in LAST[:, 0] if z0 + 1e-3 < z < z1 - 1e-3), z1)]
    m.rings(loops, mat, tint, cap=False, hard=0.6)
    m.fan(loops[0], -Z, mat, tint)
    m.fan(loops[-1], Z, mat, tint)


def sole(m, z0, z1, mat, tint, rows=((0.97, 0.0), (1.0, 0.003), (1.0, 0.010), (0.98, 0.013)), lift=_heel):
    """What the shoe stands on, a little wider than its upper."""
    z = np.linspace(z1, z0, 12)
    w = np.interp(z, LAST[:, 0], LAST[:, 1]) + 0.006
    o = np.vstack([np.column_stack([w, z]), np.column_stack([-w, z])[::-1]])
    m.rings([np.column_stack([o[:, 0] * k, y + lift(o[:, 1]), o[:, 1]]) for k, y in rows], mat, tint, hard=0.7)


def shoe(m, leather, under=(CLOTH, 0.42)):
    """Heel, instep and ankle, up to the ball of the foot."""
    mat, shade = under
    shade = leather * shade if mat == CLOTH else shade
    end = BALL[0] + 0.012
    upper(m, LAST[0, 0], end, CLOTH, leather)
    sole(m, -0.097, end, mat, shade)
    sole(m, -0.097, -0.034, CLOTH, leather * 0.36, ((0.95, 0.0), (0.99, 0.003), (1.0, 0.014)), lift=lambda z: 0 * z)
    shell(m, [(0.070, 0.045, 0.053), (0.110, 0.048, 0.057), (0.150, 0.048, 0.057), (0.172, 0.041, 0.049), (0.186, 0.025, 0.030), (0.190, 0.001, 0.001)], CLOTH, leather * 0.9, square=2.1, count=32)


def tip(m, leather, under=(CLOTH, 0.42)):
    """The rest of the shoe, which bends when it walks. It laps over the front of `shoe`."""
    mat, shade = under
    start = BALL[0] - 0.016
    upper(m, start, LAST[-1, 0], CLOTH, leather, 0.003)
    sole(m, start, 0.227, mat, leather * shade if mat == CLOTH else shade)
    m.rod(_across(start, np.linspace(-0.15, math.pi + 0.15, 24), 0.0035), 0.0034, CLOTH, 6, leather * 0.6)


def lame(m, rows, mat, tint, trim, thick=0.005):
    """A bent plate over the foot: rows of (place, how far it stands off the leather)."""
    a = np.linspace(0.10, math.pi - 0.10, 17)
    loops = [np.vstack([_across(z, a, out), _across(z, a, out - thick)[::-1]]) for z, out in rows]
    m.rings(loops, mat, tint, cap=False, hard=0.7)
    m.rod(loops[0][: len(a)], 0.0034, trim, 5)
    return [loop[: len(a)] for loop in loops]


def sabaton(m, mat, tint, trim):
    """Plates over the foot that lap like scales, and one around the heel."""
    for z, deep, out in ((-0.012, 0.062, 0.012), (0.034, 0.050, 0.010), (0.070, 0.048, 0.009), (0.104, 0.044, 0.008)):
        lame(m, [(z, out), (z + deep * 0.5, out - 0.001), (z + deep, out - 0.004)], mat, tint, trim)
    plate(m, [(0.022, 0.056, 0.070, -0.030), (0.060, 0.057, 0.071, -0.030), (0.098, 0.054, 0.066, -0.030)], 92, 268, 0.006, mat, tint, 16, (trim, 0.0036))


def sabaton_tip(m, mat, tint, trim):
    """The pointed plate over the toes."""
    rows = [(BALL[0] - 0.014, 0.010), (0.160, 0.008), (0.190, 0.007), (0.212, 0.007), (0.226, 0.006)]
    end = lame(m, rows, mat, tint, trim)[-1]
    point = end.mean(0) + (0, -0.006, 0.016)
    m.rings([end, point + (end - point) * 0.12], mat, tint, cap=False, hard=0.6)
    ridge = [_across(z, np.array([math.pi / 2]), out)[0] for z, out in rows]
    m.rod(np.array([*ridge, point]), [0.0058, 0.0056, 0.0052, 0.0046, 0.0040, 0.0020], trim, 7)
