"""What people bring who have to live in a ruin: beds, a table, weapons, stakes."""

import math

import numpy as np

from pieces import crate_at, lantern, piece, sheet
from shapes import BARK, BONE, CLOTH, GLOW, IRON, PLANKS, STEEL, STRAW, UP, WAX, turn, unit

LINEN = np.array([0.78, 0.72, 0.62])
WOOL = np.array([0.46, 0.20, 0.16])
HIDE = np.array([0.44, 0.35, 0.27])


def cushion(m, at, size, mat, tint, spin=0.0, sag=0.0, count=(9, 5)):
    """A filled cloth: a round-cornered pillow of the given size, lying on the ground."""
    nx, nz = count[0] * 2 - 1, count[1] * 2 - 1
    w, h, d = size
    r = m.rng
    lumps = r.normal(0, 0.05, (nz, nx))
    for side in (1, -1):
        p, uv = [], []
        for j in range(nz):
            for i in range(nx):
                u, v = i / (nx - 1) * 2 - 1, j / (nz - 1) * 2 - 1
                body = (max(1 - abs(u) ** 3.2, 0) * max(1 - abs(v) ** 2.6, 0)) ** 0.42
                y = h * (0.42 + side * body * (0.5 + lumps[j, i] * (side > 0))) - sag * (1 - u * u) * h * (side > 0)
                p.append((u * w / 2 * (1 - 0.06 * v * v), max(y, 0.0), v * d / 2 * (1 - 0.05 * u * u)))
                uv.append((u * w / 2, v * d / 2))
        start = m.mark()
        sheet(m, np.array(p), np.array(uv), nx, nz, mat, tint)
        m.move(start, turn(UP, spin), at)


@piece("bedroll", variants=2, soft=True)
def bedroll(m):
    """A sleeping place: a sack of straw, a blanket thrown back, a rolled coat for the head."""
    r = m.rng
    k = int(m.name[-1])
    cushion(m, (0, 0, 0), (0.92, 0.24, 2.0), CLOTH, HIDE * 0.85)
    ease = lambda t: (lambda c: c * c * (3 - 2 * c))(min(max(t, 0.0), 1.0))
    waves = [(r.uniform(3, 10), r.uniform(-7, 7), r.uniform(0, 6.3), r.uniform(0.008, 0.020)) for _ in range(6)]
    nx, nz = 27, 21
    p, uv = [], []
    for j in range(nz):
        for i in range(nx):
            u, v = i / (nx - 1) * 2 - 1, j / (nz - 1)
            # It lies on the sack, falls over its sides and drags on the ground.
            flat = min(abs(u) * 0.80, 0.38) + max(abs(u) * 0.80 - 0.38, 0) * 0.55
            x = math.copysign(flat, u) + 0.05 * math.sin(v * 5 + k)
            z = -0.36 + 0.14 * math.sin(u * 1.9 + k * 2) + v * 1.42
            high = 0.225 * (1 - ease((abs(x) - 0.36) / 0.20)) * (1 - ease((z - 0.86) / 0.24))
            folds = sum(a * math.sin(fx * x + fz * z + s) for fx, fz, s, a in waves)
            back = 0.065 * math.exp(-((v / 0.09) ** 2))
            p.append((x, max(high + abs(folds) + back, 0.0) + 0.012, z))
            uv.append((u * 0.8, v * 1.42))
    sheet(m, np.array(p), np.array(uv), nx, nz, CLOTH, WOOL * 0.62 if k == 1 else np.array([0.19, 0.22, 0.26]))
    m.rod([(-0.36, 0.27, -0.80), (0, 0.29, -0.83), (0.36, 0.27, -0.78)], [0.11, 0.135, 0.11], CLOTH, 10, LINEN * 0.62)
    for i in range(34):
        a, q = r.uniform(0, 6.3), r.uniform(0.8, 1.15)
        at = np.array([0.52 * q * math.cos(a), 0.02, 1.08 * q * math.sin(a)])
        d = unit([r.normal(), r.uniform(0, 0.25), r.normal()]) * r.uniform(0.08, 0.17)
        m.rod([at - d, at + d], 0.006, STRAW, 3, r.uniform(0.8, 1.3), cap=False)


@piece("woodpile", variants=1)
def woodpile(m):
    """Split logs stacked between stakes, and the block on which they were split."""
    r = m.rng
    for row in range(5):
        count = 9 - row % 2 - 2 * (row == 4)
        for i in range(count):
            x = (i - (count - 1) / 2) * 0.20 + r.normal(0, 0.012)
            y, q, half = 0.095 + row * 0.168, r.uniform(0.078, 0.102), r.uniform(0.40, 0.50)
            a, b = np.array([x, y, -half]), np.array([x + r.normal(0, 0.015), y + r.normal(0, 0.01), half])
            m.rod([a, b], q, BARK, 7, r.uniform(0.7, 1.0))
            for end, s in ((a, -1), (b, 1)):
                m.rod([end, end + np.array([0, 0, 0.008 * s])], q * 0.84, PLANKS, 7, r.uniform(1.0, 1.35))
    for s in (-1, 1):
        for z in (-0.28, 0.28):
            m.beam((s * 0.98, 0, z), (s * 1.02, 1.08, z), 0.06, 0.06)
    m.lathe([(0.27, 0.0), (0.25, 0.10), (0.235, 0.42)], BARK, 12, wobble=0.05, centre=(-1.55, 0, 0.30))
    m.lathe([(0.225, 0.421), (0.02, 0.428)], PLANKS, 12, centre=(-1.55, 0, 0.30), tint=1.2)
    head = np.array([-1.55, 0.50, 0.30])
    grip = unit([0.62, 0.72, 0.30])
    m.rod([head - grip * 0.05, head + grip * 0.62], 0.016, PLANKS, 6, 0.9)
    m.beam(head + np.array([-0.05, -0.10, 0.0]), head + np.array([0.03, 0.07, 0.0]), 0.03, 0.09, STEEL, 0.004)


@piece("lanterns", variants=1, fire=(0, 1.97, 0))
def lanterns(m):
    """A rope between two poles: three lanterns, and the ribbons of those who passed."""
    r = m.rng
    hang = lambda x: 2.90 - 0.42 * (1 - (x / 3.0) ** 2)
    for s in (-1, 1):
        m.rod([(s * 3.06, -0.1, 0), (s * 3.02, 1.5, 0.02), (s * 2.98, 3.08, 0)], [0.052, 0.045, 0.036], PLANKS, 7, 0.8)
        m.rod([(s * 3.0, 2.90, 0), (s * 3.95, 0.0, 0.3)], 0.010, STRAW, 5, 0.7, cap=False)
        m.beam((s * 3.90, -0.05, 0.27), (s * 4.00, 0.22, 0.33), 0.045, 0.045)
    m.rod([(x, hang(x), 0) for x in np.linspace(-3, 3, 19)], 0.012, STRAW, 5, 0.75, cap=False)
    for x in (-1.65, 0.0, 1.65):
        lantern(m, (x, hang(x) - 0.68, 0))
        if x:
            m.lathe([(0.004, 0.205), (0.017, 0.235), (0.012, 0.27), (0.002, 0.31)], GLOW, 7, centre=(x, hang(x) - 0.68, 0), tint=np.array([1.0, 0.42, 0.10]))
    for x in (-2.55, -2.2, -0.95, -0.7, 0.62, 0.9, 2.3, 2.62):
        long, wide = r.uniform(0.26, 0.52), r.uniform(0.045, 0.075)
        colour = [np.array([0.62, 0.10, 0.07]), np.array([0.75, 0.66, 0.50]), np.array([0.20, 0.28, 0.42])][r.integers(3)]
        p = [((x + (i - 0.5) * wide), hang(x) - long * j / 5, 0.05 * math.sin(j * 1.1 + x) * j / 5) for j in range(6) for i in range(2)]
        sheet(m, np.array(p), np.array([(q[0], q[1]) for q in p]), 2, 6, CLOTH, colour)


@piece("table", variants=1)
def table(m):
    """A trestle table with a map, a skull that holds it down, and a candle."""
    r = m.rng
    for x in (-0.72, 0.72):
        for s in (-1, 1):
            m.beam((x, 0, s * 0.36), (x, 0.78, s * 0.10), 0.07, 0.07)
        m.beam((x, 0.72, -0.38), (x, 0.72, 0.38), 0.07, 0.08)
    m.beam((-0.72, 0.32, 0), (0.72, 0.32, 0), 0.05, 0.08)
    for i in range(5):
        m.beam((-1.05, 0.79, -0.36 + i * 0.18), (1.05 + r.normal(0, 0.03), 0.79, -0.36 + i * 0.18), 0.172, 0.04, warp=r.normal(0, 0.004))
    nx, nz = 9, 7
    p = [((i / 8 - 0.5) * 0.92 - 0.18, 0.815 + 0.012 * math.sin(i * 1.4) * (j in (0, 6)) + (0.03 if i in (0, 8) else 0), (j / 6 - 0.5) * 0.60) for j in range(nz) for i in range(nx)]
    sheet(m, np.array(p), np.array([(q[0], q[2]) for q in p]), nx, nz, CLOTH, np.array([1.25, 1.10, 0.82]))
    for a, b in (((-0.45, -0.1), (0.1, 0.12)), ((-0.3, 0.2), (0.12, -0.18)), ((0.0, 0.22), (0.14, 0.02))):
        m.rod([(a[0], 0.822, a[1]), ((a[0] + b[0]) / 2, 0.822, (a[1] + b[1]) / 2 + 0.05), (b[0], 0.822, b[1])], 0.004, IRON, 3, 0.5, cap=False)
    m.stone((-0.52, 0.87, 0.20), (0.15, 0.13, 0.17), BONE, facets=16)
    m.lathe([(0.075, 0.81), (0.08, 0.825), (0.03, 0.83), (0.028, 0.835)], IRON, 12, centre=(0.62, 0, -0.18))
    m.lathe([(0.026, 0.83), (0.027, 0.97), (0.012, 0.985)], WAX, 8, centre=(0.62, 0, -0.18))
    m.block((0.46, 0.812, 0.10), (0.78, 0.872, 0.32), mat=CLOTH, tint=np.array([0.42, 0.16, 0.12]), chip=0, rough=0)
    m.block((0.475, 0.818, 0.105), (0.785, 0.866, 0.315), mat=CLOTH, tint=np.array([1.2, 1.1, 0.9]), chip=0, rough=0, bevel=0.004)


@piece("bench", variants=1)
def bench(m):
    m.beam((-0.85, 0.44, 0), (0.85, 0.44, 0), 0.30, 0.06, warp=0.008)
    for x in (-0.62, 0.62):
        for s in (-1, 1):
            m.beam((x, 0, s * 0.17), (x * 0.95, 0.43, s * 0.09), 0.055, 0.055)


@piece("rack", variants=1)
def rack(m):
    """Spears, swords and shields on a frame of poles."""
    r = m.rng
    for x in (-0.95, 0.95):
        for s in (-1, 1):
            m.beam((x, 0, s * 0.34), (x, 1.30, s * -0.03), 0.06, 0.06)
    for y in (0.42, 1.18):
        m.beam((-1.05, y, 0.12 if y < 1 else 0.02), (1.05, y, 0.12 if y < 1 else 0.02), 0.055, 0.055)
    for i, x in enumerate((-0.74, -0.52, -0.30)):
        foot, head = np.array([x, 0.02, 0.34]), np.array([x + r.normal(0, 0.03), 2.05 + 0.1 * i, -0.13])
        d = unit(head - foot)
        m.rod([foot, head], 0.019, PLANKS, 6, 0.85)
        m.rod([head - d * 0.06, head + d * 0.02, head + d * 0.09, head + d * 0.30], [0.024, 0.026, 0.040, 0.002], STEEL, 4)
    for i, x in enumerate((-0.02, 0.18)):
        foot, head = np.array([x, 0.06, 0.32]), np.array([x, 1.10, 0.05])
        d = unit(head - foot)
        across = np.array([1.0, 0, 0])
        out = np.cross(across, d)
        m.hexa([foot + d * (0.82 * a) + across * 0.026 * b * (1 - 0.5 * (a == 0)) + out * 0.007 * c for a in (0, 1) for b in (-1, 1) for c in (-1, 1)], mat=STEEL, bevel=0.004, chip=0, rough=0)
        m.beam(foot + d * 0.83 - across * 0.11, foot + d * 0.83 + across * 0.11, 0.022, 0.026, IRON, 0.004)
        m.rod([foot + d * 0.84, foot + d * 1.03], 0.017, CLOTH, 6, HIDE)
        m.stone(foot + d * 1.06, (0.05, 0.05, 0.05), IRON, facets=10)
    centre = np.array([0.62, 0.62, 0.24])
    lean = turn((1, 0, 0), -0.30)
    start = m.mark()
    m.lathe([(0.02, 0.085), (0.09, 0.075), (0.10, 0.045), (0.26, 0.03), (0.36, 0.0), (0.37, -0.012), (0.02, -0.012)], PLANKS, 20, wrap=2.0, cap=False)
    m.lathe([(0.352, 0.004), (0.378, 0.006), (0.378, -0.018), (0.350, -0.016)], IRON, 24, cap=False)
    m.lathe([(0.10, 0.048), (0.095, 0.080), (0.02, 0.098)], IRON, 16, cap=False)
    m.move(start, lean @ turn((1, 0, 0), math.pi / 2), centre)


@piece("pot", variants=1, soft=True)
def pot(m):
    """A cauldron on a chain between three poles; it hangs over the camp fire."""
    top = np.array([0.0, 1.92, 0.0])
    for i in range(3):
        a = i * 2.094 + 0.4
        foot = np.array([math.cos(a), 0, math.sin(a)]) * 0.98
        d = unit(top - foot)
        m.rod([foot, top + d * 0.22], 0.028, PLANKS, 6, 0.8)
    m.rod([top + UP * 0.03, top - UP * 0.05], 0.065, CLOTH, 8, HIDE)
    for i in range(8):
        m.rod([top - UP * (0.05 + i * 0.09), top - UP * (0.13 + i * 0.09)], 0.011, IRON, 4)
    y = 0.72
    m.lathe([(0.02, y - 0.02), (0.16, y), (0.25, y + 0.10), (0.27, y + 0.22), (0.235, y + 0.34), (0.25, y + 0.37), (0.275, y + 0.38), (0.25, y + 0.385), (0.215, y + 0.35), (0.22, y + 0.28), (0.02, y + 0.27)], IRON, 20, cap=False)
    m.rod([(-0.25, y + 0.35, 0), (-0.17, y + 0.52, 0), (0, y + 0.58, 0), (0.17, y + 0.52, 0), (0.25, y + 0.35, 0)], 0.010, IRON, 5)


@piece("sacks", variants=2)
def sacks(m):
    """Grain sacks, thrown down in a heap."""
    k = int(m.name[-1])
    r = m.rng
    lie = [((-0.36, 0, 0.0), 0.2), ((0.36, 0, 0.06), -0.15), ((0.0, 0.27, 0.02), 1.4)] if k == 1 else [((0.0, 0, 0.0), 0.5), ((0.55, 0, 0.30), 1.9)]
    for at, spin in lie:
        tint = LINEN * r.uniform(0.72, 0.95)
        cushion(m, at, (0.86, 0.36, 0.56), CLOTH, tint, spin, count=(8, 6))
        end = turn(UP, spin) @ np.array([0.43, 0.17, 0]) + np.asarray(at)
        way = turn(UP, spin) @ np.array([1.0, 0.25, 0])
        m.rod([end - way * 0.03, end + way * 0.03, end + way * 0.06, end + way * 0.13], [0.07, 0.034, 0.045, 0.075], CLOTH, 8, tint)
        m.rod([end + way * 0.02, end + way * 0.045], 0.042, STRAW, 8, 0.8)


@piece("goods", variants=1)
def goods(m):
    """Crates under a tied canvas."""
    crate_at(m, (-0.45, 0, 0.0), 0.72, 0.08)
    crate_at(m, (0.36, 0, 0.05), 0.62, -0.2)
    nx, nz = 25, 17
    p = []
    for j in range(nz):
        for i in range(nx):
            u, v = i / (nx - 1) * 2 - 1, j / (nz - 1) * 2 - 1
            q = max(abs(u) ** 1.0, abs(v))
            crown = 0.80 if u < 0.0 else 0.70
            fall = np.clip((q - 0.62) / 0.38, 0, 1)
            y = crown * (1 - fall**1.6) + 0.03 * math.sin(7 * u + 2 * v) * (1 - fall) + 0.035 * fall * math.sin(18 * math.atan2(v, u))
            out = 1 + 0.10 * fall * math.sin(18 * math.atan2(v, u))
            p.append((u * 1.02 * (0.86 + 0.14 * fall) * out, max(y, 0.01), v * 0.62 * (0.86 + 0.14 * fall) * out))
    p = np.array(p)
    sheet(m, p, p[:, [0, 2]] * 1.0, nx, nz, CLOTH, np.array([0.52, 0.50, 0.44]))
    for x in (-0.5, 0.42):
        q = [(x, 0.02, -0.70), (x, 0.58, -0.56), (x, 0.80 if x < 0 else 0.71, -0.34), (x, 0.80 if x < 0 else 0.71, 0.34), (x, 0.58, 0.56), (x, 0.02, 0.70)]
        m.rod(q, 0.013, STRAW, 5, 0.75)


@piece("stakes", variants=2)
def stakes(m):
    """Sharpened poles against what comes at night, 3 m of them."""
    r = m.rng
    k = int(m.name[-1])
    m.rod([(-1.55, 0.52, 0.0), (0, 0.55, 0.02), (1.55, 0.50, 0.0)], [0.065, 0.075, 0.06], PLANKS, 7, 0.75)
    for i in range(14):
        x = -1.45 + i * 0.223 + r.normal(0, 0.03)
        s = 1 if i % 2 else -1
        foot = np.array([x, -0.10, -0.46 * s])
        head = np.array([x + r.normal(0, 0.05), 1.18 + r.normal(0, 0.09), 0.50 * s])
        d = unit(head - foot)
        thick = r.uniform(0.045, 0.062)
        if k == 2 and i in (5, 6, 7):
            head = foot + d * r.uniform(0.55, 0.8)
        m.rod([foot, head - d * 0.26, head], [thick, thick * 0.92, 0.006], PLANKS, 7, r.uniform(0.7, 1.05), cap=False)
        if i % 4 == 1:
            m.rod([(x - 0.06, 0.45, 0.02), (x + 0.06, 0.62, 0.02)], 0.085, STRAW, 7, 0.7)


@piece("signpost", variants=1)
def signpost(m):
    """Boards that once told pilgrims the way."""
    m.beam((0, -0.2, 0), (0.05, 2.45, 0.02), 0.13, 0.13, tint=0.85)
    for y, a, length in ((2.12, 0.35, 0.92), (1.80, 2.6, 0.80), (1.50, -0.7, 0.70)):
        d = np.array([math.cos(a), 0.03, math.sin(a)])
        side = np.array([-d[2], 0, d[0]])
        at = np.array([0.04, y, 0.0]) + side * 0.075
        m.beam(at - d * 0.18, at + d * length, 0.035, 0.21, tint=1.05)
        tip = at + d * length
        m.hexa([tip + d * (0.17 * a_) + UP * 0.105 * b * (1 - 0.92 * a_) + side * 0.0175 * c for a_ in (0, 1) for b in (-1, 1) for c in (-1, 1)], mat=PLANKS, bevel=0.004, chip=0, tint=1.05)
        for q in (-0.05, 0.07):
            m.stone(at + d * q + side * 0.02 + UP * q, (0.03, 0.03, 0.03), IRON, facets=9)


@piece("awning", variants=1, fire=(0.0, 1.62, 0.35))
def awning(m):
    """A striped cloth on four poles, higher in front, with a lantern below: a trader's roof."""
    r = m.rng
    wide, deep = 1.75, 1.25
    tops = {(x, z): 2.42 if z > 0 else 1.92 for x in (-wide, wide) for z in (-deep, deep)}
    for (x, z), y in tops.items():
        m.beam((x, -0.05, z), (x * 0.99, y + 0.12, z * 0.98), 0.062, 0.062)
        peg = np.array([x * 1.28, 0.03, z * 1.62])
        m.rod([(x, y, z), peg], 0.007, STRAW, 4, 0.8, cap=False)
        m.rod([peg - UP * 0.06, peg + UP * 0.10], [0.022, 0.016], PLANKS, 5, 0.8)
    for z, y in ((deep, 2.40), (-deep, 1.90)):
        m.beam((-wide, y, z), (wide, y, z), 0.05, 0.05)
    bands, across, along = 7, 5, 15
    hues = (np.array([0.50, 0.17, 0.12]), np.array([0.74, 0.66, 0.52]))
    drop = [r.uniform(0.20, 0.30) for _ in range(bands + 1)]
    for b in range(bands):
        p, uv = [], []
        for j in range(along):
            v = j / (along - 1)
            for i in range(across):
                u = (b + i / (across - 1)) / bands
                x = (u * 2 - 1) * (wide + 0.08)
                if v <= 0.86:
                    w = v / 0.86
                    y = 1.94 + 0.50 * w - 0.17 * math.sin(math.pi * w) * (0.55 + 0.45 * math.sin(math.pi * u)) - 0.02 * math.cos(u * 6 * math.pi)
                    z = -deep - 0.06 + (2 * deep + 0.12) * w
                else:
                    # The strip that hangs down in front, cut to a tongue at every band.
                    w = (v - 0.86) / 0.14
                    tongue = drop[b] * (0.62 + 0.38 * math.sin(math.pi * i / (across - 1)))
                    y = 2.44 - 0.02 * math.cos(u * 6 * math.pi) - tongue * w
                    z = deep + 0.06 + 0.035 * math.sin(math.pi * w)
                p.append((x, y, z))
                uv.append((x, v * 3.2))
        sheet(m, np.array(p), np.array(uv), across, along, CLOTH, hues[b % 2] * r.uniform(0.86, 1.08))
    m.rod([(0.0, 2.40, deep), (0.0, 2.21, 0.35), (0.0, 1.92, -deep)], 0.012, STRAW, 4, 0.8, cap=False)
    lantern(m, (0.0, 1.45, 0.35))
