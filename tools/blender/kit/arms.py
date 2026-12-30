"""Weapons and shields.

The grip lies on the origin, the length runs along y, the cutting edge looks along x.
A shield shows its front towards -z: strapped to a left arm that is its outside.
A bow has its string on the -x side. Sizes are a little larger than life: from the
game's camera a true sword is a thread.
"""

import math

import numpy as np

from pieces import moulding, piece  # noqa: F401
from shapes import BONE, BRONZE, CLOTH, COALS, GLOW, GOLD, IRON, PLANKS, STEEL, UP, arc, noise1, turn, unit

DARK = np.array([0.62, 0.60, 0.60])
EMBER = np.array([1.6, 0.50, 0.08])
SOUL = np.array([0.18, 1.15, 1.05])


def blade(m, line, thick, mat=STEEL, tint=1.0, fuller=0.0, nicks=0, fade=0.35):
    """A blade along y. `line`: rows of (y, x of the back, x of the edge). A groove of
    the share `fuller` of the width runs down the middle; `nicks` bite into the edge."""
    line = np.asarray(line, float)
    y = np.unique(np.concatenate([np.linspace(line[0, 0], line[-1, 0], 26), line[:, 0]]))
    back, edge = np.interp(y, line[:, 0], line[:, 1]), np.interp(y, line[:, 0], line[:, 2])
    wide = np.maximum(edge - back, 1e-3)
    for at in m.rng.choice(np.arange(3, len(y) - 3), min(nicks, len(y) - 6), replace=False) if nicks else ():
        edge[at] -= wide[at] * m.rng.uniform(0.10, 0.28)
    loops = []
    for i in range(len(y)):
        share = (y[i] - y[0]) / (y[-1] - y[0])
        t = thick / 2 * (1 - fade * share) * min(1.0, wide[i] / wide.max() + 0.25)
        mid, w = (back[i] + edge[i]) / 2, (edge[i] - back[i]) / 2
        f = fuller * w
        deep = t * 0.45 if fuller else t
        ring = [(mid + w, 0), (mid + w * 0.62, -t), (mid + f, -t * 0.98), (mid + f * 0.6, -deep), (mid - f * 0.6, -deep), (mid - f, -t * 0.98), (mid - w * 0.62, -t),
                (mid - w, 0), (mid - w * 0.62, t), (mid - f, t * 0.98), (mid - f * 0.6, deep), (mid + f * 0.6, deep), (mid + f, t * 0.98), (mid + w * 0.62, t)]
        loops.append([(px, y[i], pz) for px, pz in ring])
    return m.rings(loops, mat, tint, hard=0.985)


def grip(m, a, b, radius=0.019, mat=CLOTH, tint=(0.20, 0.13, 0.09), turns=None):
    """A bound handle between two heights."""
    n = turns or max(3, int((b - a) / 0.028))
    prof = []
    for i in range(n):
        y = a + (b - a) * i / n
        d = (b - a) / n
        prof += [(radius * 0.92, y), (radius * 1.12, y + d * 0.35), (radius * 1.12, y + d * 0.65)]
    prof.append((radius * 0.92, b))
    return m.lathe(prof, mat, 9, tint=np.array(tint), cap=False)


def knob(m, y, r, mat=BRONZE, tint=1.0, sides=12, flat=0.8):
    return m.lathe([(r * 0.35, y - r * flat), (r * 0.8, y - r * flat * 0.7), (r, y), (r * 0.8, y + r * flat * 0.7), (r * 0.35, y + r * flat)], mat, sides, tint=tint)


def guard(m, y, half, thick=0.030, droop=0.05, mat=BRONZE, tint=1.0, tip=0.026):
    """A cross-guard whose arms bend towards the point."""
    xs = np.linspace(-half, half, 13)
    path = np.column_stack([xs, y + droop * (np.abs(xs) / half) ** 2.2, np.zeros(13)])
    m.rod(path, np.interp(np.abs(xs), [0, half * 0.85, half], [thick * 0.95, thick * 0.55, thick * 0.6]), mat, 8, tint)
    m.block((-thick * 1.7, y - thick * 1.0, -thick * 1.15), (thick * 1.7, y + thick * 1.25, thick * 1.15), mat=mat, tint=tint, bevel=0.008, rough=0.0, chip=0)
    for s in (-1, 1):
        start = m.mark()
        knob(m, 0, tip, mat, tint, 8)
        m.move(start, offset=(s * half, y + droop, 0))


def crystal(m, at, size, tint, count=1, lean=0.35):
    """Pointed crystals that glow."""
    r = m.rng
    for i in range(count):
        start = m.mark()
        big = size * (1.0 if i == 0 else r.uniform(0.45, 0.75))
        w = big * r.uniform(0.20, 0.27)
        a = np.arange(6) / 6 * 2 * math.pi + r.uniform(0, 1)
        ring = lambda q, y: np.column_stack([q * np.cos(-a), np.full(6, y), q * np.sin(-a)])
        m.rings([ring(w * 0.55, -big * 0.42), ring(w, -big * 0.12), ring(w * 0.92, big * 0.18), ring(1e-3, big * 0.62)], GLOW, tint, cap=False, hard=0.999)
        way = turn((0, 1, 0), r.uniform(0, 6.3)) @ turn((1, 0, 0), 0.0 if i == 0 else r.uniform(lean * 0.6, lean * 1.6))
        m.move(start, way, np.asarray(at, float) + (0 if i == 0 else way @ np.array([0, big * 0.1, 0])))


def shaft(m, a, b, radius, mat=PLANKS, tint=(0.62, 0.50, 0.42), crook=0.012, sides=9):
    n = 14
    y = np.linspace(a, b, n)
    path = np.column_stack([noise1(m.rng, n, 2) * crook, y, noise1(m.rng, n, 2) * crook])
    fit = np.interp(y, [a, 0.0, b], [radius * 0.85, radius, radius * 1.05])
    path[np.argmin(np.abs(y))] *= np.array([0, 1, 0])
    return m.rod(path, fit, mat, sides, np.array(tint))


def ferrule(m, y, radius, height=0.05, mat=BRONZE, tint=1.0):
    return m.lathe([(radius, y - height / 2), (radius * 1.28, y - height * 0.38), (radius * 1.28, y + height * 0.38), (radius, y + height / 2)], mat, 10, tint=tint)


# ---- greatswords of the Warden


@piece("greatsword", held=True)
def greatsword(m):
    """The oath blade: broad, plain, notched by use."""
    blade(m, [(0.17, -0.058, 0.058), (0.30, -0.060, 0.060), (1.12, -0.050, 0.050), (1.30, -0.036, 0.036), (1.42, 0.0, 0.002)], 0.024, tint=0.92, fuller=0.34, nicks=4)
    guard(m, 0.155, 0.155, droop=0.035, tint=0.85)
    grip(m, -0.24, 0.13, 0.021)
    knob(m, -0.275, 0.040, tint=0.85)


@piece("greatsword_cinder", held=True)
def greatsword_cinder(m):
    """Broken once and held together by fire: dark halves with a glowing seam."""
    blade(m, [(0.17, -0.070, 0.070), (0.42, -0.078, 0.080), (0.60, -0.062, 0.070), (1.10, -0.076, 0.082), (1.34, -0.050, 0.060), (1.50, 0.012, 0.016)], 0.030, IRON, 0.85, nicks=6)
    y = np.linspace(0.22, 1.38, 22)
    for side in (-1, 1):
        x = noise1(m.rng, 22, 4) * 0.030
        m.rod(np.column_stack([x, y, np.full(22, side * 0.0135)]), np.interp(y, [0.22, 0.5, 1.38], [0.004, 0.0085, 0.003]), GLOW, 5, EMBER)
        for i in (4, 9, 13, 17):
            d = m.rng.choice([-1, 1]) * m.rng.uniform(0.025, 0.045)
            m.rod(np.array([(x[i], y[i], side * 0.0135), (x[i] + d * 0.6, y[i] + 0.03, side * 0.0125), (x[i] + d, y[i] + 0.07, side * 0.009)]), [0.006, 0.0045, 0.002], GLOW, 5, EMBER)
    guard(m, 0.155, 0.175, 0.034, droop=0.07, mat=IRON, tint=0.8)
    crystal(m, (0, 0.165, 0), 0.075, EMBER)
    grip(m, -0.26, 0.12, 0.022, tint=(0.14, 0.07, 0.05))
    knob(m, -0.30, 0.044, IRON, 0.8)


@piece("greatsword_saint", held=True)
def greatsword_saint(m):
    """A blade for processions, gilded, with a pierced base."""
    blade(m, [(0.30, -0.055, 0.055), (0.42, -0.088, 0.088), (0.56, -0.060, 0.060), (1.22, -0.064, 0.064), (1.36, -0.050, 0.050), (1.52, 0.0, 0.002)], 0.024, tint=1.25, fuller=0.30)
    for s in (-1, 1):
        m.rod(np.array([(s * 0.030, 0.16, 0), (s * 0.075, 0.22, 0), (s * 0.055, 0.32, 0)]), [0.014, 0.017, 0.012], GOLD, 8)
    guard(m, 0.155, 0.19, 0.030, droop=0.09, mat=GOLD, tip=0.032)
    m.lathe([(0.0001, -0.03), (0.030, 0.0), (0.0001, 0.03)], GLOW, 8, centre=(0, 0.235, 0), tint=np.array([1.5, 1.05, 0.45]), cap=False)
    grip(m, -0.25, 0.12, 0.021, tint=(0.40, 0.36, 0.30))
    knob(m, -0.295, 0.046, GOLD)
    ferrule(m, -0.06, 0.022, 0.03, GOLD)


# ---- bows of the Stalker


def bow(m, half, reach, belly, mat, tint, radius, string=0.0035, curl=0.10):
    """Two limbs that swing out along +x and back to the string at -x."""
    limbs = []
    for s in (-1, 1):
        t = np.linspace(0, 1, 12)
        y = s * half * (t - 0.06 * np.sin(t * math.pi))
        x = belly * np.sin(np.clip(t * 1.05, 0, 1) * math.pi) ** 0.9 * 0.8 - reach * t**2.0 + curl * np.clip((t - 0.80) / 0.20, 0, 1) ** 2
        path = np.column_stack([x, y, np.zeros(12)])
        m.rod(path, np.interp(t, [0, 0.12, 0.75, 1], [radius * 1.05, radius, radius * 0.68, radius * 0.42]), mat, 7, tint)
        limbs.append(path)
    ends = [limb[-2] for limb in limbs]
    m.rod(np.array([ends[0], (ends[0] + ends[1]) / 2, ends[1]]), string, CLOTH, 4, 1.5)
    return limbs


@piece("bone_bow", held=True)
def bone_bow(m):
    """Two great ribs bound to a grip of leather."""
    limbs = bow(m, 0.74, 0.30, 0.13, BONE, 0.86, 0.030)
    grip(m, -0.10, 0.10, 0.030, tint=(0.24, 0.15, 0.10))
    for limb in limbs:
        for i in (3, 6):
            a, b = limb[i], limb[i + 1]
            m.rod(np.array([a, (a + b) / 2, b]), [0.031, 0.034, 0.029], CLOTH, 7, np.array([0.22, 0.14, 0.10]))
        tip = limb[8]
        m.rod(np.array([tip, tip + (0.05, np.sign(tip[1]) * 0.015, 0), tip + (0.085, np.sign(tip[1]) * 0.05, 0)]), [0.014, 0.009, 0.002], BONE, 5, 0.9)


@piece("thorn_bow", held=True)
def thorn_bow(m):
    """Black root wood, all spikes, with coals under the bark."""
    limbs = bow(m, 0.80, 0.34, 0.16, PLANKS, np.array([0.34, 0.27, 0.25]), 0.034, curl=0.16)
    grip(m, -0.10, 0.10, 0.032, tint=(0.12, 0.07, 0.06))
    for limb in limbs:
        for i in range(2, 11):
            a = limb[i]
            way = unit([1.0, np.sign(a[1]) * m.rng.uniform(0.2, 1.2), m.rng.uniform(-0.5, 0.5)]) * m.rng.uniform(0.05, 0.11)
            m.rod(np.array([a, a + way * 0.5, a + way]), [0.014, 0.008, 0.0015], PLANKS, 5, np.array([0.34, 0.27, 0.25]))
        for z in (-1, 1):
            m.rod(limb[2:9] + np.array([0.0, 0, z * 0.024]), [0.003, 0.006, 0.007, 0.006, 0.007, 0.005, 0.002], GLOW, 5, EMBER)


@piece("horn_bow", held=True)
def horn_bow(m):
    """A guard's war bow: dark horn, bronze sleeves."""
    limbs = bow(m, 0.76, 0.28, 0.17, PLANKS, np.array([0.55, 0.40, 0.30]), 0.030, curl=0.18)
    grip(m, -0.09, 0.09, 0.031, tint=(0.30, 0.10, 0.09))
    for limb in limbs:
        for i, r in ((2, 0.036), (6, 0.032), (10, 0.024)):
            a, b = limb[i], limb[min(i + 1, 11)]
            m.rod(np.array([a, a + (b - a) * 0.5, b]), [r * 0.95, r * 1.08, r * 0.92], BRONZE, 8, 1.05)


# ---- staffs of the Embercaller and the Soulbinder


@piece("ember_staff", held=True)
def ember_staff(m):
    """An iron basket of coals on a charred pole."""
    shaft(m, -0.88, 0.66, 0.021, tint=(0.42, 0.33, 0.28))
    for y in (-0.86, -0.12, 0.12, 0.60):
        ferrule(m, y, 0.022, 0.05, tint=0.85)
    m.lathe([(0.024, 0.62), (0.055, 0.68), (0.085, 0.76), (0.092, 0.80)], BRONZE, 12, tint=0.9, cap=False)
    for i in range(6):
        a = i / 6 * 2 * math.pi
        c, s = math.cos(a), math.sin(a)
        m.rod(np.array([(0.085 * c, 0.76, 0.085 * s), (0.112 * c, 0.86, 0.112 * s), (0.088 * c, 0.97, 0.088 * s), (0.035 * c, 1.06, 0.035 * s)]), [0.009, 0.010, 0.008, 0.003], BRONZE, 5, 0.9)
    crystal(m, (0, 0.88, 0), 0.20, EMBER, 4, 0.30)


@piece("sun_staff", held=True)
def sun_staff(m):
    """A broken ring of bronze around a burning core."""
    shaft(m, -0.90, 0.64, 0.021, tint=(0.36, 0.30, 0.28))
    for y in (-0.88, -0.14, 0.12, 0.62):
        ferrule(m, y, 0.022, 0.05, GOLD)
    for r, z, a0, a1 in ((0.19, 0.0, -80, 240), (0.13, 0.0, -30, 170)):
        path = arc((0, 0.86), r, a0, a1, 22)
        m.rod(np.column_stack([path, np.full(22, z)]), np.interp(np.linspace(0, 1, 22), [0, 0.5, 1], [0.012, 0.020, 0.006]), GOLD, 7)
    for i in range(7):
        a = math.radians(-60 + i * 48)
        d = np.array([math.cos(a), math.sin(a), 0])
        c = np.array([0, 0.86, 0])
        m.rod(np.array([c + d * 0.19, c + d * 0.25, c + d * m.rng.uniform(0.28, 0.33)]), [0.014, 0.009, 0.001], GOLD, 5)
    m.lathe([(0.0001, -0.07), (0.045, -0.045), (0.064, 0.0), (0.045, 0.045), (0.0001, 0.07)], GLOW, 12, centre=(0, 0.86, 0), tint=EMBER, cap=False)


@piece("bone_staff", held=True)
def bone_staff(m):
    """A spine for a pole, a horned skull, a teal flame between the horns."""
    from nature import skull

    shaft(m, -0.90, 0.60, 0.019, BONE, (0.80, 0.76, 0.70), 0.006)
    for i in range(15):
        y = -0.80 + i * 0.095
        if abs(y) > 0.10:
            m.lathe([(0.018, y - 0.022), (0.034, y - 0.008), (0.034, y + 0.010), (0.018, y + 0.024)], BONE, 7, tint=m.tone(0.06) * 0.85)
    grip(m, -0.09, 0.09, 0.024, tint=(0.10, 0.17, 0.18))
    skull(m, (0, 0.60, 0.0), 0.24, 0.0, np.array([0.95, 0.90, 0.80]))
    for s in (-1, 1):
        path = np.array([(s * 0.07, 0.76, 0), (s * 0.17, 0.79, -0.01), (s * 0.215, 0.90, 0.0), (s * 0.17, 1.02, 0.02), (s * 0.10, 1.07, 0.03)])
        m.rod(path, [0.030, 0.028, 0.022, 0.014, 0.003], BONE, 7, np.array([0.42, 0.37, 0.33]))
    crystal(m, (0, 0.94, 0), 0.17, SOUL, 3, 0.25)


@piece("lantern_staff", held=True)
def lantern_staff(m):
    """A shepherd's crook with a caged soul."""
    shaft(m, -0.90, 0.72, 0.020, tint=(0.40, 0.36, 0.34))
    for y in (-0.88, -0.12, 0.12, 0.70):
        ferrule(m, y, 0.021, 0.05)
    hook = np.vstack([[(0, 0.72)], arc((0.14, 0.92), 0.15, 190, -10, 12)])
    m.rod(np.column_stack([hook, np.zeros(len(hook))]), np.linspace(0.021, 0.010, len(hook)), IRON, 7, 0.9)
    c = np.array([0.288, 0.70, 0])
    m.rod(np.array([(0.288, 0.89, 0), (0.288, 0.83, 0)]), 0.005, IRON, 5)
    m.lathe([(0.012, 0.13), (0.055, 0.095), (0.062, 0.08)], BRONZE, 8, centre=c, tint=0.9, cap=False)
    m.lathe([(0.030, -0.10), (0.062, -0.085), (0.062, -0.065)], BRONZE, 8, centre=c, tint=0.9)
    for i in range(6):
        a = i / 6 * 2 * math.pi
        q = np.array([0.055 * math.cos(a), 0, 0.055 * math.sin(a)])
        m.rod(np.array([c + q + UP * -0.07, c + q * 1.15, c + q + UP * 0.085]), 0.005, BRONZE, 5)
    m.lathe([(0.0001, -0.055), (0.036, -0.02), (0.030, 0.03), (0.0001, 0.075)], GLOW, 8, centre=c, tint=SOUL, cap=False)


# ---- what the enemies carry


@piece("falchion", held=True)
def falchion(m):
    """Heavy, rusty, wide towards the point."""
    blade(m, [(0.08, -0.030, 0.034), (0.40, -0.034, 0.052), (0.66, -0.030, 0.086), (0.76, -0.002, 0.080), (0.86, 0.056, 0.060)], 0.018, IRON, 1.05, nicks=6)
    guard(m, 0.065, 0.085, 0.018, 0.02, IRON, 0.8, 0.018)
    grip(m, -0.10, 0.05, 0.018)
    knob(m, -0.12, 0.028, IRON, 0.8)


@piece("round_shield", held=True)
def round_shield(m):
    """Boards in a dented iron ring; a piece is missing."""
    r = m.rng
    radius, y = 0.36, -0.36
    gone = r.uniform(0.4, 1.1)
    while y < 0.36:
        w = min(r.uniform(0.09, 0.13), 0.36 - y)
        half = math.sqrt(max(radius**2 - max(abs(y), abs(y + w)) ** 2, 0.0025))
        right = half * (r.uniform(0.35, 0.7) if gone - 0.45 < y / radius < gone else 1.0)
        m.block((y + 0.004, -half, -0.012), (y + w - 0.004, right, 0.012), mat=PLANKS, tint=m.tone(0.1) * np.array([0.66, 0.55, 0.50]), bevel=0.005, rough=0.003, chip=0)
        y += w
    ring = arc((0, 0), radius, 75, 75 + 292, 34)
    m.rod(np.column_stack([ring, r.normal(0, 0.004, 34)]), 0.017, IRON, 6, 0.9)
    for a in (0.6, 2.2, 3.7, 5.3):
        d = np.array([math.cos(a), math.sin(a), 0])
        m.beam(d * 0.07 + (0, 0, -0.016), d * 0.35 + (0, 0, -0.016), 0.035, 0.010, IRON, 0.003, 0.9)
    start = m.mark()
    m.lathe([(0.105, 0.0), (0.095, 0.022), (0.055, 0.060), (0.0001, 0.078)], IRON, 14, tint=1.1, cap=False)
    m.move(start, turn((1, 0, 0), -math.pi / 2), (0, 0, -0.014))


@piece("tower_shield", held=True)
def tower_shield(m):
    """A door for one man: bent bronze plate, the seal in its middle."""
    half, low, high = 0.33, -0.62, 0.50
    xs = np.linspace(-half, half, 9)
    bend = lambda x: 0.16 * (x / half) ** 2
    ys = np.linspace(low, high, 10)
    top = lambda x: high + 0.10 * (1 - abs(x) / half)
    for z, sign in ((-0.018, -1), (0.012, 1)):
        p, n, f = [], [], []
        for y in ys:
            for x in xs:
                t = (y - low) / (high - low)
                p.append((x, low + (top(x) - low) * t, bend(x) + z))
                n.append(unit([-0.32 * x / half**2 * -sign * -1, 0, sign]) if sign > 0 else unit([0.32 * x / half**2, 0, -1]))
        k = len(xs)
        for i in range(len(ys) - 1):
            for j in range(k - 1):
                a, b, c, d = i * k + j, i * k + j + 1, (i + 1) * k + j + 1, (i + 1) * k + j
                f += [(a, b, c), (a, c, d)] if sign > 0 else [(a, c, b), (a, d, c)]
        m.add(p, n, f, IRON, 0.95)
    rim = np.array([(x, low, bend(x)) for x in xs] + [(half, y, bend(half)) for y in ys[1:]] + [(x, top(x), bend(x)) for x in xs[::-1][1:]] + [(-half, y, bend(half)) for y in ys[::-1][1:]])
    m.rod(rim, 0.022, BRONZE, 7, 1.0)
    m.beam((0, low + 0.02, -0.03), (0, high + 0.06, -0.03), 0.055, 0.022, BRONZE, 0.006, 0.95)
    m.beam((-half + 0.02, 0.0, 0.10), (0, 0.0, -0.03), 0.055, 0.022, BRONZE, 0.006, 0.95)
    m.beam((half - 0.02, 0.0, 0.10), (0, 0.0, -0.03), 0.055, 0.022, BRONZE, 0.006, 0.95)
    start = m.mark()
    m.lathe([(0.15, 0.0), (0.15, 0.018), (0.118, 0.024), (0.112, 0.014), (0.06, 0.018), (0.052, 0.034), (0.0001, 0.040)], BRONZE, 20, tint=1.15, cap=False)
    m.lathe([(0.105, 0.016), (0.066, 0.020)], GLOW, 20, tint=EMBER * 0.8, cap=False)
    m.move(start, turn((1, 0, 0), -math.pi / 2), (0, 0, -0.036))
    for y in (low + 0.12, high - 0.10):
        for x in (-0.24, 0.24):
            start = m.mark()
            knob(m, 0, 0.022, BRONZE, 1.1, 8)
            m.move(start, offset=(x, y, bend(x) - 0.022))


@piece("maul", held=True)
def maul(m):
    """A block of masonry in an iron cage: it once stood in a wall."""
    from shapes import ASHLAR

    shaft(m, -0.62, 0.98, 0.030, tint=(0.48, 0.38, 0.32))
    for y in (-0.60, -0.20, 0.20, 0.66):
        ferrule(m, y, 0.031, 0.06, IRON, 0.9)
    m.block((-0.33, 0.70, -0.19), (0.33, 1.06, 0.19), mat=ASHLAR, tint=0.95, bevel=0.03, rough=0.012, chip=0.5)
    for x in (-0.24, 0.24):
        for (a, b) in (((x, 0.69, -0.20), (x, 1.07, -0.20)), ((x, 0.69, 0.20), (x, 1.07, 0.20)), ((x, 0.685, -0.21), (x, 0.685, 0.21)), ((x, 1.075, -0.21), (x, 1.075, 0.21))):
            m.beam(a, b, 0.07, 0.022, IRON, 0.005, 1.0)
    for s in (-1, 1):
        for y, z in ((0.79, -0.09), (0.79, 0.09), (0.97, -0.09), (0.97, 0.09)):
            m.rod(np.array([(s * 0.32, y, z), (s * 0.37, y, z), (s * 0.43, y, z)]), [0.036, 0.026, 0.002], IRON, 6, 1.1)


@piece("censer_mace", held=True)
def censer_mace(m):
    """A church censer on a bar: pierced bronze with embers inside."""
    m.rod(np.array([(0, -0.22, 0), (0, 0.2, 0), (0, 0.74, 0)]), 0.021, IRON, 8, 0.85)
    grip(m, -0.18, 0.12, 0.024)
    knob(m, -0.24, 0.036)
    for y in (0.18, 0.56):
        ferrule(m, y, 0.022, 0.05)
    c = (0, 0.84, 0)
    m.lathe([(0.03, -0.15), (0.10, -0.11), (0.135, -0.045), (0.135, -0.025)], BRONZE, 12, centre=c, cap=False)
    m.lathe([(0.135, 0.025), (0.130, 0.05), (0.085, 0.11), (0.030, 0.15), (0.012, 0.22), (0.0001, 0.25)], BRONZE, 12, centre=c, cap=False)
    m.lathe([(0.108, -0.09), (0.118, 0.0), (0.105, 0.09)], GLOW, 12, centre=c, tint=EMBER, cap=False)
    for i in range(8):
        a = i / 8 * 2 * math.pi
        d = np.array([math.cos(a), 0, math.sin(a)])
        q = np.array(c) + d * 0.135
        m.rod(np.array([q + UP * -0.03, q + UP * 0.03]), 0.012, BRONZE, 5)
        if i % 2 == 0:
            m.rod(np.array([q, q + d * 0.04, q + d * 0.085]), [0.022, 0.015, 0.002], BRONZE, 6)


@piece("ember_crozier", held=True)
def ember_crozier(m):
    """The staff of Malrec: a bishop's crook as tall as a man, coals in the spiral."""
    m.rod(np.array([(0, -1.05, 0), (0, 0, 0), (0, 0.95, 0)]), [0.026, 0.032, 0.036], IRON, 9, 0.9)
    for y in (-1.0, -0.45, 0.28, 0.62, 0.92):
        ferrule(m, y, 0.036, 0.08)
    grip(m, -0.14, 0.14, 0.036)
    turns = np.linspace(0, 1, 34)
    ang = np.radians(180 - turns * 470)
    rad = np.interp(turns, [0, 0.45, 1], [0.30, 0.27, 0.075])
    centre = np.array([0.27, 1.28])
    crook = np.column_stack([centre[0] + rad * np.cos(ang), centre[1] + rad * np.sin(ang), np.zeros(34)])
    crook = np.vstack([[(0, 0.95, 0)], [(-0.02, 1.12, 0)], crook[1:]])
    m.rod(crook, np.linspace(0.044, 0.020, len(crook)), BRONZE, 9)
    for i in range(3, 26, 3):
        a = crook[i]
        out = unit(a - np.array([*centre, 0]))
        m.rod(np.array([a + out * 0.03, a + out * 0.08, a + out * 0.14 + UP * 0.03]), [0.026, 0.017, 0.002], BRONZE, 6)
    m.lathe([(0.0001, -0.085), (0.055, -0.055), (0.078, 0.0), (0.055, 0.055), (0.0001, 0.085)], GLOW, 12, centre=(*centre, 0), tint=EMBER, cap=False)
    m.rod(np.array([(0, -1.05, 0), (0, -1.15, 0), (0, -1.28, 0)]), [0.030, 0.020, 0.002], IRON, 7)


@piece("spear", held=True)
def spear(m):
    """The marsh guards' leaf-bladed spear."""
    shaft(m, -0.95, 0.88, 0.017, tint=(0.52, 0.42, 0.36))
    ferrule(m, 0.86, 0.019, 0.07)
    ferrule(m, -0.93, 0.018, 0.05)
    blade(m, [(0.90, -0.018, 0.018), (1.00, -0.055, 0.055), (1.08, -0.050, 0.050), (1.32, 0.0, 0.002)], 0.020, tint=1.0)
    for s in (-1, 1):
        m.rod(np.array([(0, 0.90, 0), (s * 0.06, 0.93, 0), (s * 0.085, 1.00, 0)]), [0.012, 0.010, 0.003], BRONZE, 5)


@piece("scythe", held=True)
def scythe(m):
    """The reaper's: a pole and one long crescent."""
    shaft(m, -0.80, 0.98, 0.020, tint=(0.30, 0.26, 0.25), crook=0.02)
    for y in (-0.78, -0.14, 0.16, 0.92):
        ferrule(m, y, 0.021, 0.06, IRON, 0.9)
    start = m.mark()
    t = np.linspace(0, 1, 22)
    outer = np.column_stack([0.95 * t, 0.26 * np.sin(t * math.pi * 0.86) - 0.20 * t**2])
    inner = np.column_stack([0.95 * t, 0.26 * np.sin(t * math.pi * 0.86) - 0.20 * t**2 - 0.17 * (1 - t) ** 0.55 * np.minimum(1, 0.4 + t * 4)])
    loops = [[(a[0], a[1], 0.0), (a[0] * 0.7 + b[0] * 0.3, a[1] * 0.7 + b[1] * 0.3, 0.012 * (1 - s * 0.7)), (b[0], b[1], 0.0), (a[0] * 0.7 + b[0] * 0.3, a[1] * 0.7 + b[1] * 0.3, -0.012 * (1 - s * 0.7))] for a, b, s in zip(outer, inner, t)]
    m.rings(loops, STEEL, 0.95, hard=0.985)
    m.move(start, offset=(-0.03, 0.95, 0))
    m.block((-0.05, 0.86, -0.04), (0.06, 1.04, 0.04), mat=IRON, tint=0.9, bevel=0.01, rough=0.002, chip=0)


@piece("bell_hammer", held=True)
def bell_hammer(m):
    """Vesper's: the clapper of a great bell on a chain-bound bar."""
    m.rod(np.array([(0, -0.55, 0), (0, 0.2, 0), (0, 0.92, 0)]), [0.028, 0.030, 0.034], IRON, 8, 0.85)
    grip(m, -0.40, 0.12, 0.033, tint=(0.12, 0.20, 0.22))
    knob(m, -0.60, 0.05)
    c = (0, 1.05, 0)
    m.lathe([(0.05, -0.22), (0.12, -0.18), (0.21, -0.04), (0.235, 0.06), (0.20, 0.16), (0.10, 0.23), (0.03, 0.27)], BRONZE, 16, centre=c, tint=1.0)
    m.lathe([(0.216, -0.03), (0.243, 0.06), (0.226, 0.10)], GLOW, 16, centre=c, tint=SOUL * 0.7, cap=False)
    for i in range(8):
        a = i / 8 * 2 * math.pi
        d = np.array([math.cos(a), 0, math.sin(a)])
        m.rod(np.array([np.array(c) + d * 0.225 + UP * 0.03, np.array(c) + d * 0.27 + UP * 0.03, np.array(c) + d * 0.32 + UP * 0.05]), [0.032, 0.022, 0.002], BRONZE, 6)


@piece("claw_blade", held=True)
def claw_blade(m):
    """Three hooked blades on a bar across the fist."""
    m.rod(np.array([(0, -0.06, 0), (0, 0.0, 0), (0, 0.06, 0)]), 0.014, CLOTH, 6, np.array([0.2, 0.12, 0.09]))
    for y in (-0.055, 0.0, 0.055):
        path = np.array([(0.02, y, 0), (0.12, y * 1.2, -0.01), (0.24, y * 1.35, -0.045), (0.33, y * 1.4, -0.11)])
        m.rod(path, [0.013, 0.017, 0.012, 0.001], BONE, 6, 0.9)


@piece("arrow", held=True)
def arrow(m):
    """An arrow: flies along +y."""
    m.rod(np.array([(0, -0.42, 0), (0, 0.0, 0), (0, 0.36, 0)]), 0.0085, BONE, 5, 0.9)
    blade(m, [(0.34, -0.012, 0.012), (0.39, -0.034, 0.034), (0.52, 0.0, 0.001)], 0.014, tint=1.2)
    for i in range(3):
        a = i / 3 * 2 * math.pi
        d = np.array([math.cos(a), 0, math.sin(a)])
        p = np.array([UP * -0.42, UP * -0.24, UP * -0.40 + d * 0.050, UP * -0.27 + d * 0.030])
        n = np.cross(UP, d)
        m.add(np.vstack([p, p]), np.vstack([np.tile(n, (4, 1)), np.tile(-n, (4, 1))]), [(0, 1, 3), (0, 3, 2), (4, 7, 5), (4, 6, 7)], CLOTH, 1.1)


# ---- what flies about when something breaks


@piece("chip", variants=3, held=True)
def chip(m):
    """A splinter of masonry."""
    from shapes import ASHLAR

    size = m.rng.uniform(0.13, 0.20)
    m.stone((0, size * 0.25, 0), (size * 1.3, size * 0.75, size), ASHLAR, facets=9)


def shard(m, foot, way, long, wide):
    """A splinter of ice: five or six uneven faces under a slanting point. Every face is there
    twice, for those who look through at it and for those who look at it. A point carries how
    far it lies from the two sides of its face, how high over the ground, how far from the edge
    between shaft and point (all in quarter metres but the height, which is a share of 1.2 m),
    and whether its face is seen from within (`assets/shaders/ice.wgsl`)."""
    r = m.rng
    n = int(r.integers(5, 7))
    a = (np.arange(n) + r.uniform(-0.28, 0.28, n)) / n * 2 * math.pi + r.uniform(0, 6.3)
    q = wide * r.uniform(0.70, 1.15, n)
    ring = lambda k, y: np.column_stack([k * q * np.cos(a), y, k * q * np.sin(a)])
    place = lambda p: np.atleast_2d(p) @ np.asarray(way).T + foot
    low, top = place(ring(0.82, np.full(n, -0.16 * long))), place(ring(0.88, long * r.uniform(0.50, 0.80, n)))
    tip = place((r.uniform(-0.4, 0.4) * wide, long, r.uniform(-0.4, 0.4) * wide))[0]
    heart = low.mean(0) * 0.6 + top.mean(0) * 0.4
    off = lambda p, a, b: np.linalg.norm(np.cross(p - a, unit(b - a)), axis=1)
    faces = []
    for i in range(n):
        j = (i + 1) % n
        for p, left, right in ((np.array([low[i], low[j], top[j], top[i]]), (low[i], top[i]), (low[j], top[j])), (np.array([top[i], top[j], tip]), (top[i], tip), (top[j], tip))):
            normal = np.cross(p[1] - p[0], p[-1] - p[0])
            order = np.array([(0, k, k + 1) for k in range(1, len(p) - 1)])
            if normal @ (p.mean(0) - heart) < 0:
                normal, order = -normal, order[:, ::-1]
            knows = np.column_stack([np.clip(p[:, 1] / 1.2, 0, 1), np.minimum(off(p, top[i], top[j]) * 4, 1.6), np.zeros(len(p))])
            faces.append((p, normal, order, knows, np.column_stack([off(p, *left), off(p, *right)]) * 4))
    for within in (1, 0):
        for p, normal, order, knows, sides in faces:
            m.add(p, np.tile(-normal if within else normal, (len(p), 1)), order[:, ::-1] if within else order, GLOW, knows + (0, 0, within), uv=sides)


@piece("ice", variants=3, held=True)
def ice(m):
    """Ice that broke out of the ground: a long splinter, and shorter ones that lean away from it."""
    r = m.rng
    shard(m, np.zeros(3), turn(UP, r.uniform(0, 6.3)) @ turn((1, 0, 0), r.uniform(0.02, 0.12)), 1.0, 0.125)
    for i in range(5):
        around = turn(UP, (i + r.uniform(-0.35, 0.35)) / 5 * 2 * math.pi)
        long = r.uniform(0.26, 0.68)
        shard(m, around @ (0, 0, r.uniform(0.05, 0.13)), around @ turn((1, 0, 0), r.uniform(0.30, 0.85)), long, long * r.uniform(0.13, 0.20))


@piece("meteor", held=True)
def meteor(m):
    """A rock whose hollows burn."""
    m.stone((0, 0, 0), (1.0, 0.85, 0.9), COALS, tint=1.5, facets=16)
