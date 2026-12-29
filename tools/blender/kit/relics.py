"""The things of the story: the sealed door, seals, reliquaries, shrines, the rift, the way.

What moves is a piece of its own: the door rolls about its middle, a lid turns about its
hinge, a seal floats. All of them show their front towards +z.
"""

import math

import numpy as np

from arms import EMBER, SOUL
from pieces import piece
from shapes import ASHLAR, BRONZE, CLIFF, CLOTH, GLOW, GOLD, IRON, PLANKS, UP, turn, unit
from worn import ring_path

LYING = turn((1, 0, 0), math.pi / 2)  # what was turned around y now looks towards +z
PARCHMENT = np.array([1.15, 1.02, 0.78])
DULL = np.array([0.80, 0.42, 0.10])


def round_the(m, angle, radius):
    """A point on a clock face; the angle runs from the right, counter-clockwise."""
    return np.array([radius * math.cos(angle), radius * math.sin(angle), 0.0])


def disc(m, profile, mat, tint=1.0, sides=72, hard=0.8):
    """Turned work that looks towards +z: (radius, height towards the front)."""
    start = m.mark()
    a = np.arange(sides) / sides * 2 * math.pi
    loops = [[(max(r, 1e-4) * math.cos(t), max(r, 1e-4) * math.sin(t), z) for t in a] for r, z in profile]
    m.rings(loops, mat, tint, cap=False, hard=hard)
    return start


def bar(m, a, b, width, z, high, mat, tint=1.0):
    """A raised stroke on a face that looks towards +z."""
    a, b = np.array([*a, 0.0]), np.array([*b, 0.0])
    along = unit(b - a)
    side = np.array([-along[1], along[0], 0.0]) * width / 2
    a, b = a - along * width * 0.3, b + along * width * 0.3
    low = np.array([a - side * 1.5, b - side * 1.5, b + side * 1.5, a + side * 1.5]) + (0, 0, z)
    top = np.array([a - side, b - side, b + side, a + side]) + (0, 0, z + high)
    return m.rings([low, top], mat, tint, cap=False, hard=0.98).fan(top, (0, 0, 1), mat, tint)


GRID = [(x, y) for y in range(4) for x in range(3)]
STROKES = [(0, 3), (3, 6), (6, 9), (1, 4), (4, 7), (7, 10), (2, 5), (5, 8), (8, 11), (0, 4), (4, 8), (3, 7), (7, 11), (2, 4), (4, 6), (5, 7), (7, 9), (0, 2), (9, 11), (3, 5), (6, 8)]


def sign(m, angle, radius, size, z, high, mat, tint):
    """A letter nobody can read, standing on a ring."""
    r = m.rng
    out, along = np.array([math.cos(angle), math.sin(angle)]), np.array([math.sin(angle), -math.cos(angle)])
    for k in r.choice(len(STROKES), r.integers(3, 6), replace=False):
        ends = [GRID[i] for i in STROKES[k]]
        a, b = (out * (radius + (y / 3 - 0.5) * size) + along * (x / 2 - 0.5) * size * 0.62 for x, y in ends)
        bar(m, a, b, size * 0.12, z, high, mat, tint)


def socket_at(k):
    return math.pi / 2 + k * 2 * math.pi / 3


@piece("seal_door", variants=1, held=True)
def seal_door(m):
    """The wheel of bronze that closes the nave: 7.8 m across, turned about its middle."""
    disc(m, [(3.90, -0.42), (3.90, 0.20), (3.80, 0.30), (3.60, 0.30), (3.52, 0.20), (3.50, 0.10)], BRONZE, 0.80, 96)
    disc(m, [(3.50, 0.10), (2.86, 0.10)], IRON, 0.62, 96)
    disc(m, [(2.86, 0.10), (2.84, 0.24), (2.76, 0.30), (2.66, 0.30), (2.58, 0.22), (2.56, 0.02)], BRONZE, 0.95, 96)
    disc(m, [(2.56, 0.02), (1.16, 0.02)], IRON, 0.75, 96)
    disc(m, [(1.16, 0.02), (1.14, 0.26), (1.06, 0.34), (0.96, 0.34), (0.90, 0.24)], BRONZE, 0.95, 64)
    disc(m, [(0.90, 0.24), (0.84, 0.22), (0.60, 0.36), (0.34, 0.44), (0.0001, 0.46)], IRON, 0.9, 48)
    disc(m, [(3.90, -0.42), (0.0001, -0.42)], IRON, 0.5, 64)
    # Iron teeth on the rim, letters on the band.
    for i in range(48):
        a = i / 48 * 2 * math.pi
        start = m.mark()
        m.lathe([(0.075, 0.0), (0.068, 0.035), (0.035, 0.062), (0.0001, 0.070)], GOLD if i % 4 == 0 else IRON, 8, tint=0.8, cap=False)
        m.move(start, LYING, round_the(m, a, 3.70) + (0, 0, 0.30))
    for i in range(44):
        sign(m, (i + 0.5) / 44 * 2 * math.pi, 3.18, 0.40, 0.10, 0.045, GOLD, 0.75)
    # Twelve lancets around the hub, their points outwards.
    for i in range(12):
        a = (i + 0.5) / 12 * 2 * math.pi + math.pi / 2
        out, side = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
        half = lambda r: r * math.tan(math.pi / 12) - 0.035
        arch = []
        for s in (-1, 1):
            leg = [out * 1.20 + side * s * half(1.20), out * 1.70 + side * s * half(1.70)]
            bend = [out * (1.70 + 0.72 * math.sin(t)) + side * s * half(1.95) * math.cos(t) ** 0.8 for t in np.linspace(0.15, math.pi / 2, 7)]
            arch.append(leg + bend)
        line = np.array(arch[0] + arch[1][::-1][1:]) + (0, 0, 0.06)
        m.rod(line, 0.042, BRONZE, 7, 1.0)
    for i in range(12):
        a = i / 12 * 2 * math.pi + math.pi / 2
        out = np.array([math.cos(a), math.sin(a), 0])
        if i % 4:
            m.rod(np.array([out * 1.16, out * 2.56]) + (0, 0, 0.05), 0.060, BRONZE, 8, 0.85)
            start = m.mark()
            m.lathe([(0.12, 0.0), (0.10, 0.06), (0.0001, 0.09)], GOLD, 10, tint=0.8, cap=False)
            m.move(start, LYING, out * 2.36 + (0, 0, 0.08))
    # A sun on the hub.
    for i in range(16):
        a = i / 16 * 2 * math.pi
        d, s = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
        long = 0.80 if i % 2 == 0 else 0.62
        bend = 0.05 if i % 2 else 0.0
        z = lambda r: 0.46 - 0.24 * (r / 0.9) ** 1.6 + 0.025
        line = [d * r + s * bend * math.sin(r * 7) + (0, 0, z(r)) for r in np.linspace(0.25, long, 6)]
        m.rod(np.array(line), [0.050, 0.052, 0.046, 0.036, 0.022, 0.002], GOLD, 6, 0.85)
    start = m.mark()
    m.lathe([(0.27, 0.0), (0.26, 0.05), (0.19, 0.11), (0.0001, 0.15)], GOLD, 20, tint=0.9, cap=False)
    m.move(start, LYING, (0, 0, 0.42))
    # Three empty sockets wait for the seals.
    for k in range(3):
        at = round_the(m, socket_at(k), 1.86)
        for profile, mat, tint in (
            ([(0.62, 0.02), (0.60, 0.22), (0.54, 0.27), (0.48, 0.23), (0.46, 0.13)], GOLD, 0.85),
            ([(0.46, 0.13), (0.0001, 0.12)], IRON, 0.16),
        ):
            m.move(disc(m, profile, mat, tint, 32), offset=at)


@piece("seal_door_light", variants=1, held=True)
def seal_door_light(m):
    """What burns in the door while it opens: laid over its face."""
    for radius, thick in ((3.51, 0.030), (2.85, 0.026), (1.17, 0.026)):
        a = np.linspace(0, 2 * math.pi, 97)
        m.rod(np.column_stack([radius * np.cos(a), radius * np.sin(a), np.full(97, 0.12)]), thick, GLOW, 5, EMBER, cap=False)
    for i in range(12):
        if i % 4:
            a = i / 12 * 2 * math.pi + math.pi / 2
            out = np.array([math.cos(a), math.sin(a), 0])
            for s in (-0.085, 0.085):
                side = np.array([-math.sin(a), math.cos(a), 0]) * s
                m.rod(np.array([out * 1.18 + side, out * 2.54 + side]) + (0, 0, 0.05), 0.016, GLOW, 4, EMBER)


@piece("gate_ring", variants=1)
def gate_ring(m):
    """The ring of stone the door rolls behind; its foot is sunk into the ground."""
    middle, inner, outer = 2.6, 3.52, 4.70
    lowest = -math.asin((middle + 0.45) / outer)
    count = 21
    edges = np.linspace(lowest, math.pi - lowest, count + 1)
    for i, (a, b) in enumerate(zip(edges[:-1], edges[1:])):
        proud = 0.10 if i % 2 == 0 else 0.0
        key = i == count // 2
        lo, hi = inner - (0.10 if key else 0), outer + (0.45 if key else proud)
        front, back = 0.62 + proud * 0.6 + (0.14 if key else 0), -0.52
        corners = []
        for r, t in ((lo, b), (hi, b), (lo, a), (hi, a)):
            for z in (back, front):
                corners.append(((r * math.cos(t)), middle + r * math.sin(t), z))
        c = np.array(corners)
        # as CORNERS: x, then y, then z
        m.hexa(c[[0, 1, 2, 3, 4, 5, 6, 7]], bevel=0.05, rough=0.012, chip=0.12)
    # Mouldings on the face, a hood with leaves outside.
    arc = np.linspace(lowest, math.pi - lowest, 72)
    for radius, z, size in ((inner + 0.16, 0.66, 0.055), (inner + 0.34, 0.68, 0.075), (outer - 0.26, 0.68, 0.060)):
        line = np.column_stack([radius * np.cos(arc), middle + radius * np.sin(arc), np.full(72, z)])
        m.rod(line, size, ASHLAR, 8, m.tone(0.05), cap=False)
    hood = np.linspace(-0.12, math.pi + 0.12, 60)
    line = np.column_stack([(outer + 0.12) * np.cos(hood), middle + (outer + 0.12) * np.sin(hood), np.full(60, 0.30)])
    m.sweep(line, [(-0.34, -0.10), (0.36, -0.10), (0.40, 0.04), (0.26, 0.16), (-0.24, 0.20)], np.column_stack([np.cos(hood), np.sin(hood), np.zeros(60)]), joints=0.9)
    for i in range(23):
        t = -0.05 + (math.pi + 0.10) * i / 22
        if abs(t - math.pi / 2) < 0.12:
            continue
        out = np.array([math.cos(t), math.sin(t), 0])
        at = out * (outer + 0.36) + (0, middle, 0.32)
        m.stone(at, (0.26, 0.22, 0.26), facets=9)
        m.stone(at + out * 0.13 + UP * 0.03, (0.17, 0.15, 0.20), facets=8)
    top = middle + outer + 0.35
    m.block((-0.36, top - 0.35, -0.40), (0.36, top + 0.25, 0.66), chip=0)
    m.lathe([(0.24, top + 0.25), (0.15, top + 0.42), (0.13, top + 0.80), (0.27, top + 0.92), (0.30, top + 1.02), (0.12, top + 1.14), (0.10, top + 1.45), (0.19, top + 1.60), (0.0001, top + 2.05)], ASHLAR, 10, centre=(0, 0, 0.12))
    # A sill of worn stone, and the iron rail behind it.
    for i in range(5):
        x = -2.75 + i * 1.1
        m.block((x, -0.30, -0.50), (x + 1.08, 0.055, 0.64), bevel=0.04)
    m.block((-3.0, -0.3, -1.42), (3.0, 0.03, -0.54), mat=IRON, tint=0.7, bevel=0.02, rough=0, chip=0)


@piece("seal", variants=3, held=True)
def seal(m):
    """A seal, 0.9 m across: a thick coin with a burning sign. It looks towards +z."""
    disc(m, [(0.0001, -0.055), (0.43, -0.055), (0.455, -0.03), (0.455, 0.03), (0.43, 0.06), (0.36, 0.06), (0.345, 0.03)], GOLD, 0.95, 36)
    disc(m, [(0.345, 0.03), (0.0001, 0.03)], IRON, 0.5, 36)
    for i in range(18):
        a = i / 18 * 2 * math.pi
        start = m.mark()
        m.lathe([(0.026, 0.0), (0.020, 0.018), (0.0001, 0.026)], BRONZE, 6, tint=1.1, cap=False)
        m.move(start, LYING, round_the(m, a, 0.395) + (0, 0, 0.06))
    kind = m.name[-1]
    glow = lambda line, thick: m.rod(np.array([(x, y, 0.045) for x, y in line]), thick, GLOW, 5, EMBER)
    round_ = [(0.27 * math.cos(t), 0.27 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 33)]
    glow(round_, 0.012)
    if kind == "1":  # a flame in a bowl
        glow([(-0.17, -0.02), (-0.12, -0.13), (0, -0.17), (0.12, -0.13), (0.17, -0.02)], 0.020)
        glow([(-0.08, -0.06), (-0.10, 0.03), (-0.03, 0.10), (-0.02, 0.21), (0.05, 0.12), (0.10, 0.04), (0.07, -0.06)], 0.018)
        glow([(0, -0.05), (0.01, 0.05)], 0.014)
    elif kind == "2":  # an eye
        glow([(-0.22, 0), (-0.11, 0.09), (0, 0.12), (0.11, 0.09), (0.22, 0), (0.11, -0.09), (0, -0.12), (-0.11, -0.09), (-0.22, 0)], 0.018)
        glow([(0.055 * math.cos(t), 0.055 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 13)], 0.020)
    else:  # a blade between two moons
        glow([(0, 0.21), (0, -0.20)], 0.020)
        glow([(-0.07, -0.08), (0.07, -0.08)], 0.018)
        for s in (-1, 1):
            glow([(s * (0.17 - 0.07 * math.cos(t)), 0.03 + 0.12 * math.sin(t)) for t in np.linspace(-1.2, 1.2, 9)], 0.015)


# ---- the reliquary: a house of gold for a saint's bones


def arcade(m, x0, x1, y0, y1, z, count, mat, tint):
    wide = (x1 - x0) / count
    for i in range(count):
        c = x0 + wide * (i + 0.5)
        h = wide * 0.40
        spring = y0 + (y1 - y0) * 0.55
        line = [(c - h, y0), (c - h, spring)] + [(c - h * math.cos(t), spring + (y1 - spring) * math.sin(t)) for t in np.linspace(0.3, math.pi - 0.3, 7)] + [(c + h, spring), (c + h, y0)]
        m.rod(np.array([(x, y, z) for x, y in line]), 0.014, mat, 5, tint)


@piece("chest", variants=1)
def chest(m):
    """The lower part, 1.5 m wide, on four feet."""
    wide, deep = 0.72, 0.36
    m.block((-wide, 0.12, -deep), (wide, 0.60, deep), mat=BRONZE, tint=0.62, bevel=0.02, rough=0, chip=0)
    m.block((-wide - 0.05, 0.08, -deep - 0.05), (wide + 0.05, 0.16, deep + 0.05), mat=GOLD, tint=0.8, bevel=0.02, rough=0, chip=0)
    m.block((-wide - 0.04, 0.575, -deep - 0.04), (wide + 0.04, 0.635, deep + 0.04), mat=GOLD, tint=0.9, bevel=0.015, rough=0, chip=0)
    # The hollow, seen when the lid is up: a bed of light.
    m.block((-wide + 0.08, 0.60, -deep + 0.08), (wide - 0.08, 0.642, deep - 0.08), mat=GLOW, tint=np.array([1.2, 0.72, 0.22]), bevel=0.004, rough=0, chip=0)
    for s in (-1, 1):
        start = m.mark()
        arcade(m, -wide + 0.06, wide - 0.06, 0.18, 0.53, deep + 0.012, 5, GOLD, 1.0)
        m.move(start, turn(UP, 0 if s > 0 else math.pi))
        start = m.mark()
        arcade(m, -deep + 0.05, deep - 0.05, 0.18, 0.53, wide + 0.012, 3, GOLD, 1.0)
        m.move(start, turn(UP, s * math.pi / 2))
        for z in (-1, 1):
            at = np.array([s * (wide - 0.02), 0, z * (deep - 0.02)])
            m.lathe([(0.085, 0.0), (0.10, 0.03), (0.06, 0.07), (0.09, 0.12)], BRONZE, 10, centre=at, tint=1.0)
            m.lathe([(0.045, 0.14), (0.045, 0.60), (0.06, 0.64), (0.0001, 0.70)], GOLD, 8, centre=np.array([s * (wide + 0.02), 0, z * (deep + 0.02)]), tint=0.95, cap=False)
    for i in range(5):
        x = (-wide + 0.06) + (2 * wide - 0.12) * (i + 0.5) / 5
        gem = np.array([1.1, 0.16, 0.10]) if i % 2 == 0 else np.array([0.12, 0.40, 0.95])
        start = m.mark()
        m.lathe([(0.030, 0.0), (0.022, 0.018), (0.0001, 0.026)], GLOW, 7, tint=gem * 0.5, cap=False)
        m.move(start, LYING, (x, 0.31, deep + 0.004))


@piece("chest_lid", variants=1, held=True)
def chest_lid(m):
    """The roof of the reliquary; its hinge lies on the x axis, the roof in front of it."""
    wide, deep, high = 0.75, 0.74, 0.46
    start = m.mark()
    gable = [(-deep / 2, 0.0), (deep / 2, 0.0), (deep / 2, 0.05), (0.02, high), (-0.02, high), (-deep / 2, 0.05)]
    loops = [[(x, y, -z) for z, y in gable] for x in (-wide, wide)]
    m.rings(loops, BRONZE, 0.60, cap=False, hard=0.95)
    for s in (-1, 1):
        m.fan(np.array(loops[0 if s < 0 else 1]), (s, 0, 0), BRONZE, 0.6)
        # Two rows of tiles, a rose in the gable.
        slope = unit(np.array([0, high - 0.05, -s * (deep / 2 - 0.02)]))
        out = unit(np.array([0, deep / 2, s * high]))
        base = np.array([0, 0.05, s * deep / 2])
        for row in range(4):
            for k in range(11):
                x = -wide + 0.07 + (k + 0.5 * (row % 2)) * (2 * wide - 0.14) / 10.5
                if abs(x) > wide - 0.03:
                    continue
                at = base + slope * (0.075 + row * 0.125) + out * 0.004 + (x, 0, 0)
                c = [(-0.062, 0.06), (0.062, 0.06), (0.062, -0.03), (0.0, -0.075), (-0.062, -0.03)]
                low = np.array([at + (u, 0, 0) + slope * v for u, v in c])
                top = np.array([at + (u * 0.86, 0, 0) + slope * v * 0.86 + out * 0.016 for u, v in c])
                m.rings([low, top], GOLD if (row + k) % 5 == 0 else BRONZE, m.rng.uniform(0.75, 1.05), cap=False, hard=0.98).fan(top, out, GOLD if (row + k) % 5 == 0 else BRONZE, 0.9)
        rose = m.mark()
        m.rod(ring_path(0.085, 0, 18), 0.014, GOLD, 5, 1.0, cap=False)
        m.lathe([(0.055, 0.0), (0.035, 0.022), (0.0001, 0.030)], GLOW, 9, tint=np.array([0.55, 0.10, 0.06]), cap=False)
        m.move(rose, turn((0, 0, 1), -s * math.pi / 2), (s * wide, 0.17, 0))
    for z in (-1, 1):
        for s in (-1, 1):
            m.rod(np.array([(s * wide, 0.04, z * deep / 2), (s * wide, high, 0)]), 0.022, GOLD, 6, 1.0)
        m.rod(np.array([(-wide - 0.02, 0.03, z * (deep / 2 + 0.01)), (wide + 0.02, 0.03, z * (deep / 2 + 0.01))]), 0.026, GOLD, 6, 1.0)
    m.rod(np.array([(-wide - 0.03, high + 0.01, 0), (wide + 0.03, high + 0.01, 0)]), 0.028, GOLD, 7, 1.0)
    for i in range(9):
        x = -wide + 2 * wide * i / 8
        tall = 0.16 if i in (0, 4, 8) else 0.09
        m.lathe([(0.024, 0.0), (0.012, 0.03), (0.030, 0.05), (0.012, 0.075), (0.0001, tall)], GOLD, 7, centre=(x, high + 0.02, 0), tint=1.0, cap=False)
    m.move(start, offset=(0, 0, deep / 2))


# ---- shrines


@piece("shrine", variants=1)
def shrine(m):
    """A pointed canopy on four shafts, 3 m high; what it gives floats under it."""
    m.block((-0.78, 0, -0.78), (0.78, 0.20, 0.78), chip=0.2)
    m.block((-0.60, 0.20, -0.60), (0.60, 0.38, 0.60), chip=0.1)
    m.lathe([(0.36, 0.38), (0.30, 0.46), (0.17, 0.60), (0.15, 0.78), (0.28, 0.92), (0.34, 0.98), (0.34, 1.02), (0.24, 1.02), (0.0001, 0.97)], ASHLAR, 16, cap=False)
    m.rod(ring_path(0.345, 1.0, 26), 0.022, BRONZE, 6, 1.0, cap=False)
    for x in (-1, 1):
        for z in (-1, 1):
            at = np.array([x * 0.47, 0, z * 0.47])
            m.lathe([(0.095, 0.38), (0.105, 0.43), (0.060, 0.49), (0.055, 1.78), (0.070, 1.80), (0.055, 1.84), (0.110, 1.96), (0.110, 2.02)], ASHLAR, 10, centre=at)
            m.lathe([(0.030, 2.60), (0.075, 2.68), (0.0001, 2.86)], BRONZE, 6, centre=at, cap=False)
            m.rings([[(at[0] + a * k, y, at[2] + b * k) for a, b in ((0.09, 0.09), (0.09, -0.09), (-0.09, -0.09), (-0.09, 0.09))] for k, y in ((1.0, 2.02), (1.0, 2.26), (0.22, 2.62))])
    for i in range(4):
        start = m.mark()
        arch = [(-0.40, 1.96), (-0.38, 2.12), (-0.28, 2.32), (-0.13, 2.47), (0.0, 2.55), (0.13, 2.47), (0.28, 2.32), (0.38, 2.12), (0.40, 1.96)]
        d = 0.055
        for s in (-1, 1):
            # A gable with its arch cut out: strips between the two lines.
            inner = np.array([(x, y, s * d) for x, y in arch])
            xs = inner[:, 0]
            roof = np.array([(x * 1.15, 2.98 - abs(x * 1.15) * 1.78, s * d) for x in xs])
            quads = np.concatenate([inner, roof])
            n = len(xs)
            f = np.array([t for k in range(n - 1) for t in ((k, k + 1, n + k + 1), (k, n + k + 1, n + k))])
            if s < 0:
                f = f[:, ::-1]
            if np.dot(np.cross(quads[f[0, 1]] - quads[f[0, 0]], quads[f[0, 2]] - quads[f[0, 0]]), (0, 0, s)) < 0:
                f = f[:, ::-1]
            m.add(quads, np.tile((0, 0, s), (2 * n, 1)), f, ASHLAR, m.tone(0.05))
        m.rod(np.array([(x, y, 0.05) for x, y in arch]), 0.032, ASHLAR, 6, 1.0)
        m.rod(np.array([(-0.50, 2.09, 0.0), (0.0, 3.00, 0.0), (0.50, 2.09, 0.0)]), 0.050, ASHLAR, 6, 1.05)
        for s in (-1, 1):
            for k in range(4):
                t = 0.15 + k * 0.21
                m.stone((s * 0.50 * (1 - t), 2.09 + 0.91 * t + 0.06, 0), (0.11, 0.11, 0.12), facets=8)
        m.move(start, turn(UP, i * math.pi / 2), np.array([math.sin(i * math.pi / 2), 0, math.cos(i * math.pi / 2)]) * 0.47)
    m.rings([[(x * k, y, z * k) for x, z in ((0.40, 0.40), (0.40, -0.40), (-0.40, -0.40), (-0.40, 0.40))] for k, y in ((1.0, 2.45), (0.12, 3.55), (0.12, 3.60))])
    m.lathe([(0.05, 3.56), (0.13, 3.66), (0.05, 3.76), (0.09, 3.84), (0.0001, 4.02)], BRONZE, 8)


GIFTS = {"1": (1.5, 0.34, 0.06), "2": (1.05, 1.0, 0.25), "3": (0.24, 0.55, 1.35), "4": (0.20, 1.15, 0.45)}


@piece("shrine_gem", variants=4, held=True)
def shrine_gem(m):
    """What a shrine gives: wrath, haste, warding, plenty."""
    tint = np.array(GIFTS[m.name[-1]])
    m.lathe([(0.0001, -0.30), (0.12, -0.04), (0.13, 0.06), (0.0001, 0.24)], GLOW, 6, tint=tint, cap=False)
    for k in range(3):
        a = k / 3 * 2 * math.pi
        at = np.array([math.sin(a), 0, math.cos(a)]) * 0.22 + UP * (0.02 * k - 0.05)
        m.lathe([(0.0001, -0.085), (0.032, 0.0), (0.0001, 0.075)], GLOW, 5, centre=at, tint=tint * 0.8, cap=False)


# ---- what can be read


@piece("lectern", variants=1)
def lectern(m):
    """A leaning desk of oak with an open book and a stub of candle."""
    m.block((-0.26, 0, -0.22), (0.26, 0.08, 0.22), mat=PLANKS, tint=0.75, bevel=0.015, rough=0, chip=0)
    m.beam((0, 0.06, -0.02), (0, 0.98, -0.02), 0.15, 0.13, PLANKS, 0.02, 0.8)
    for s in (-1, 1):
        m.beam((s * 0.20, 0.08, -0.02), (s * 0.05, 0.40, -0.02), 0.05, 0.05, PLANKS, 0.01, 0.7)
    start = m.mark()
    m.block((-0.40, -0.03, -0.27), (0.40, 0.015, 0.27), mat=PLANKS, tint=0.85, bevel=0.012, rough=0, chip=0)
    m.block((-0.40, 0.01, 0.25), (0.40, 0.055, 0.285), mat=PLANKS, tint=0.8, bevel=0.008, rough=0, chip=0)
    m.block((-0.335, 0.015, -0.215), (0.335, 0.032, 0.235), mat=IRON, tint=np.array([0.55, 0.22, 0.16]), bevel=0.006, rough=0, chip=0)
    for s in (-1, 1):
        xs = np.linspace(0.0, 0.315, 8)
        high = 0.034 + 0.050 * np.sin(np.clip(xs / 0.10, 0, 1) * math.pi / 2) * np.cos(xs / 0.315 * 1.25)
        page = np.array([[(s * x, y, z) for x, y in zip(xs, high)] for z in (-0.20, 0.22)])
        n = len(xs)
        p = page.reshape(-1, 3)
        f = np.array([t for k in range(n - 1) for t in ((k, k + n, k + n + 1), (k, k + n + 1, k + 1))])
        if np.dot(np.cross(p[f[0, 1]] - p[f[0, 0]], p[f[0, 2]] - p[f[0, 0]]), UP) < 0:
            f = f[:, ::-1]
        slope = np.gradient(high, xs)
        normal = np.tile(unit(np.column_stack([-s * slope, np.ones(n), np.zeros(n)])), (2, 1))
        m.add(p, normal, f, CLOTH, PARCHMENT)
        for row in range(7):
            z = -0.15 + row * 0.05
            long = m.rng.uniform(0.6, 1.0)
            m.rod(np.array([(s * x, np.interp(x, xs, high) + 0.002, z) for x in np.linspace(0.05, 0.05 + 0.22 * long, 4)]), 0.0045, IRON, 3, 0.15, cap=False)
        m.rod(np.array([(s * 0.317, 0.034, -0.20), (s * 0.317, 0.034, 0.22)]), 0.010, CLOTH, 4, PARCHMENT * 0.7)
    m.move(start, turn((1, 0, 0), 0.52), (0, 1.02, 0))


# ---- the rift and the way


@piece("rift_shards", variants=1)
def rift_shards(m):
    """Black stone that has burst out of the ground in a ring."""
    r = m.rng
    for i in range(13):
        a = i / 13 * 2 * math.pi + r.uniform(-0.12, 0.12)
        out = np.array([math.cos(a), 0, math.sin(a)])
        side = np.array([-out[2], 0, out[0]])
        tall = r.uniform(0.7, 1.9) * (1.0 if i % 3 else 1.25)
        wide = r.uniform(0.16, 0.30)
        base = out * r.uniform(1.45, 1.75)
        lean = out * tall * r.uniform(0.15, 0.42) + side * tall * r.uniform(-0.15, 0.15)
        loops = []
        for t, k in ((-0.12, 1.15), (0.25, 1.0), (0.62, 0.66), (0.90, 0.26), (1.0, 0.02)):
            c = base + UP * tall * t + lean * max(t, 0) ** 1.4
            loops.append([c + (side * math.cos(b) * 1.25 + out * math.sin(b) * 0.75) * wide * k * (1 + 0.18 * math.sin(b * 3 + i)) for b in np.arange(6) / 6 * 2 * math.pi])
        m.rings(loops, CLIFF, 0.42, hard=0.97)
        # Fire in the seams of the inner side.
        line = np.array([base - out * wide * 0.80 * k + UP * tall * t + lean * t ** 1.4 + side * wide * 0.3 * math.sin(t * 9 + i) for t, k in ((0.0, 1.0), (0.2, 0.98), (0.4, 0.84), (0.6, 0.66))])
        m.rod(line, [0.030, 0.024, 0.018, 0.004], GLOW, 5, EMBER)
    for i in range(16):
        a, d = r.uniform(0, 2 * math.pi), r.uniform(1.0, 2.2)
        m.stone((d * math.cos(a), 0.04, d * math.sin(a)), (0.22, 0.14, 0.2), mat=CLIFF, tint=0.5)


@piece("way_ring", variants=1, held=True)
def way_ring(m):
    """Broken stones that hang in a ring, 3.8 m high; the way opens between them."""
    r = m.rng
    count = 11
    for i in range(count):
        a = (i + 0.5) / count * 2 * math.pi - math.pi / 2
        half = math.pi / count * 0.86
        push = r.uniform(0.0, 0.12)
        spin = r.uniform(-0.10, 0.10)
        lo, hi = 1.55 + push, 1.98 + push + r.uniform(0, 0.12)
        c = []
        for rad, t in ((lo, a + half), (hi, a + half), (lo, a - half), (hi, a - half)):
            for z in (-0.24, 0.24):
                c.append((rad * math.cos(t), rad * math.sin(t), z))
        middle = round_the(m, a, (lo + hi) / 2)
        c = (np.array(c) - middle) @ turn((math.cos(a), math.sin(a), 0), spin).T + middle
        m.hexa(c, bevel=0.04, rough=0.02, chip=0.4, tint=0.75)
        line = np.array([round_the(m, t, lo - 0.012) for t in np.linspace(a - half * 0.8, a + half * 0.8, 5)])
        m.rod(line, 0.018, GLOW, 5, SOUL)
        sign(m, a, (lo + hi) / 2, 0.26, 0.245, 0.012, GLOW, SOUL * 0.8)
