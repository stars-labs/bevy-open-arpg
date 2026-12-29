"""What a smith makes: hollow bodies, bent plates, rims, rivets and the setting of stones.

Shared by the pieces that are worn (`worn.py`) and by the pictures of things
(`tools/ui/things.py`), so that what lies in the bag is what shows on the body.
"""

import math

import numpy as np

from shapes import BRONZE, GLOW, GOLD, IRON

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


def bead(m, at, r, mat=GOLD, tint=1.0, sides=9):
    t = np.linspace(-1, 1, 7) * math.pi / 2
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
    deep = [(-0.150, 0.112, 0.125, 0.012, 0.010), (-0.060, 0.118, 0.132, 0.014, 0.014), (0.004, 0.121, 0.137, 0.014, 0.016)]
    shell(m, deep, IRON, tint, count=52)
    shell(m, [(0.034, 0.122, 0.138, 0.014, 0.014), (0.080, 0.118, 0.134, 0.010, 0.010), (0.125, 0.100, 0.116, 0.004, 0.006), (0.158, 0.070, 0.082, 0, 0.003), (0.176, 0.034, 0.040), (0.181, 0.001, 0.001)], IRON, tint, count=52)
    shell(m, [(-0.02, 0.112, 0.126, 0.012, 0.01), (0.06, 0.112, 0.126, 0.012, 0.01)], GLOW if eyes is not None else IRON, 0.02 if eyes is None else eyes, count=40)
    # The slit is closed again at the sides and behind.
    plate(m, [(0.000, 0.1225, 0.1385), (0.038, 0.1225, 0.1385)], 62, 298, 0.012, IRON, tint, 30)
    rim(m, 0.000, 0.121, 0.137, 0.0052, trim, front=0.014, ridge=0.016)
    rim(m, 0.036, 0.122, 0.138, 0.0058, trim, front=0.014, ridge=0.014)
    rim(m, -0.150, 0.112, 0.125, 0.0080, trim, front=0.012, ridge=0.010)
    m.rod(np.array([(0, y, z) for y, z in ((-0.148, 0.150), (-0.06, 0.163), (0.02, 0.170), (0.08, 0.158), (0.125, 0.128), (0.158, 0.088), (0.180, 0.03))]), [0.010, 0.011, 0.012, 0.010, 0.009, 0.008, 0.007], trim, 8)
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
