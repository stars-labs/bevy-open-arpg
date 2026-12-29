"""What shows on a body when it is worn, and what loot looks like on the ground.

A crown has its origin in the middle of the head, y up, the face towards +z. A shoulder
piece has it in the left shoulder joint, +x away from the body; turned around it fits
the right one. What lies on the ground stands on y = 0 and is larger than life: from the
game's camera a true ring cannot be seen.
"""

import math

import numpy as np

from arms import EMBER, blade, crystal
from pieces import piece
from shapes import BONE, BRONZE, CLOTH, GLOW, GOLD, IRON, STEEL, UP, turn, unit

LEATHER = np.array([0.24, 0.15, 0.10])
CANDLE = np.array([1.5, 1.05, 0.45])


def ring_path(radius, y=0.0, count=28, squash=1.0, open_at=0.0):
    a = np.linspace(open_at, 2 * math.pi - open_at, count)
    return np.column_stack([radius * squash * np.sin(a), np.full(count, y), radius * np.cos(a)])


@piece("crown_thorn", held=True)
def crown_thorn(m):
    """A band of black thorns with one ember over the brow."""
    r = m.rng
    for k in range(3):
        a = np.linspace(0, 2 * math.pi, 30)
        wave = 0.018 * np.sin(a * 5 + k * 2.1)
        path = np.column_stack([(0.142 + wave) * np.sin(a) * 0.92, 0.075 + 0.014 * np.cos(a * 4 + k * 2.1), (0.142 + wave) * np.cos(a) * 1.06])
        m.rod(path, 0.0105, IRON, 6, 1.0, cap=False)
    for i in range(13):
        a = i / 13 * 2 * math.pi + r.uniform(-0.08, 0.08)
        out = np.array([math.sin(a) * 0.92, 0, math.cos(a) * 1.06])
        front = max(math.cos(a), 0.0)
        long = 0.085 + 0.095 * front ** 2 + r.uniform(0, 0.02)
        base = out * 0.145 + UP * 0.078
        m.rod(np.array([base, base + out * 0.022 + UP * long * 0.5, base + out * 0.018 + UP * long]), [0.013, 0.009, 0.001], BRONZE, 6, 1.1)
    m.lathe([(0.0001, -0.026), (0.017, 0.0), (0.0001, 0.026)], GLOW, 7, centre=(0, 0.105, 0.166), tint=EMBER, cap=False)


@piece("crown_halo", held=True)
def crown_halo(m):
    """The wheel of rays that stands behind the heads of saints."""
    start = m.mark()
    for radius, thick in ((0.300, 0.013), (0.225, 0.008)):
        m.rod(ring_path(radius, count=40), thick, GOLD, 6, 1.0, cap=False)
    m.lathe([(0.286, -0.003), (0.286, 0.003)], GLOW, 40, tint=CANDLE * 0.8, cap=False)
    for i in range(24):
        a = i / 24 * 2 * math.pi
        d = np.array([math.sin(a), 0, math.cos(a)])
        long = 0.115 if i % 2 == 0 else 0.055
        m.rod(np.array([d * 0.222, d * 0.300, d * (0.300 + long)]), [0.007, 0.010, 0.001], GOLD, 5, 1.05)
    m.move(start, turn((1, 0, 0), math.pi / 2), (0, 0.10, -0.155))


def lames(m, sizes, mat, tint, rim, drop=0.055):
    """Overlapping plates that run down the arm: (reach out, half width, height)."""
    for i, (out, half, high) in enumerate(sizes):
        loops = []
        for s in np.linspace(1, -1, 11):
            a = s * 1.32
            z = half * math.sin(a)
            y = high * math.cos(a)
            loops.append([(x, y * k - drop * i + lift, z * k) for x, k, lift in ((-0.055 + out * 0.45 * i, 1.0, 0.0), (out * 0.55 + out * 0.45 * i, 1.04, 0.004), (out + out * 0.45 * i, 0.90, -0.026), (out + out * 0.45 * i, 0.82, -0.030), (-0.055 + out * 0.45 * i, 0.90, -0.012))])
        m.rings(loops, mat, tint, hard=0.93)
        edge = np.array([loop[2] for loop in loops])
        m.rod(edge, 0.0085, rim, 6, 1.1)


@piece("pauldron_bronze", held=True)
def pauldron_bronze(m):
    """Three plates with a beaded rim."""
    lames(m, [(0.105, 0.125, 0.118), (0.100, 0.112, 0.112), (0.095, 0.098, 0.104)], IRON, 1.05, BRONZE)
    for s in (-0.55, 0.0, 0.55):
        m.lathe([(0.0001, 0.015), (0.011, 0.007), (0.013, 0.0)], BRONZE, 8, centre=(0.015, 0.122 * math.cos(s) + 0.003, 0.125 * math.sin(s)), cap=False)


@piece("pauldron_saint", held=True)
def pauldron_saint(m):
    """High plates with a comb of rays and a lit seam."""
    lames(m, [(0.125, 0.150, 0.140), (0.115, 0.132, 0.132), (0.105, 0.112, 0.120)], STEEL, 0.95, GOLD)
    for i in range(5):
        s = (i - 2) / 2
        base = np.array([-0.02, 0.138 * math.cos(s * 0.9), 0.150 * math.sin(s * 0.9)])
        up = unit(np.array([-0.25, math.cos(s * 0.7), math.sin(s * 0.7)]))
        long = 0.135 - 0.05 * abs(s)
        m.rod(np.array([base, base + up * long * 0.6, base + up * long]), [0.013, 0.010, 0.001], GOLD, 6, 1.0)
    path = np.array([(0.055, 0.143 * math.cos(a), 0.152 * math.sin(a)) for a in np.linspace(-1.0, 1.0, 12)])
    m.rod(path, 0.0055, GLOW, 5, CANDLE * 0.8)


# ---- loot on the ground


@piece("drop_helm", held=True)
def drop_helm(m):
    start = m.mark()
    m.lathe([(0.150, 0.0), (0.158, 0.09), (0.155, 0.17), (0.125, 0.25), (0.070, 0.30), (0.0001, 0.315)], IRON, 18, tint=1.1, cap=False)
    m.lathe([(0.0001, 0.02), (0.146, 0.02)], IRON, 18, tint=0.12, cap=False)
    m.rod(ring_path(0.160, 0.012, 26), 0.012, BRONZE, 6, 1.1, cap=False)
    m.block((-0.012, 0.05, 0.135), (0.012, 0.27, 0.175), mat=BRONZE, tint=1.1, bevel=0.005, rough=0, chip=0)
    for s in (-1, 1):
        m.block((s * 0.055 - 0.034, 0.145, 0.135), (s * 0.055 + 0.034, 0.168, 0.162), tilt=0, mat=IRON, tint=0.06, bevel=0.004, rough=0, chip=0)
    comb = [(0, 0.31 + 0.02 * math.cos(z * 9), z) for z in np.linspace(-0.15, 0.13, 9)]
    m.rod(np.array(comb), 0.012, BRONZE, 6, 1.0)
    m.move(start, turn((1, 0, 0), -0.32), (0, 0.03, 0))


@piece("drop_chest", held=True)
def drop_chest(m):
    start = m.mark()
    loops = []
    for y, wide, deep in ((0.0, 0.17, 0.115), (0.10, 0.165, 0.12), (0.24, 0.205, 0.15), (0.36, 0.215, 0.145), (0.43, 0.17, 0.10), (0.46, 0.10, 0.075)):
        a = np.arange(18) / 18 * 2 * math.pi
        loops.append([(wide * math.sin(t), y, deep * math.cos(t) + (0.02 if math.cos(t) > 0.6 else 0)) for t in a])
    m.rings(loops, IRON, 1.1, hard=0.8)
    m.rod(np.array([(0, y, z + 0.012) for y, z in ((0.02, 0.135), (0.14, 0.148), (0.26, 0.170), (0.37, 0.160))]), 0.010, BRONZE, 6, 1.1)
    for s in (-1, 1):
        lame = m.mark()
        lames(m, [(0.085, 0.10, 0.09), (0.08, 0.09, 0.085)], BRONZE, 0.9, BRONZE)
        m.move(lame, turn(UP, 0.0 if s > 0 else math.pi), (s * 0.185, 0.335, 0))
    m.move(start, turn((1, 0, 0), -0.26), (0, 0.03, 0.05))


@piece("drop_gloves", held=True)
def drop_gloves(m):
    for s in (-1, 1):
        start = m.mark()
        m.lathe([(0.062, 0.0), (0.050, 0.07), (0.046, 0.13), (0.052, 0.17)], IRON, 10, tint=1.1, cap=False)
        m.rod(ring_path(0.064, 0.004, 14), 0.009, BRONZE, 5, 1.1, cap=False)
        m.block((-0.046, 0.15, -0.026), (0.046, 0.245, 0.026), mat=IRON, tint=1.0, bevel=0.014, rough=0, chip=0)
        for k in range(4):
            x = -0.034 + 0.023 * k
            m.rod(np.array([(x, 0.24, 0), (x, 0.29, 0.012), (x, 0.32, 0.045)]), [0.012, 0.011, 0.008], IRON, 6, 0.95)
        m.rod(np.array([(-0.05 * s, 0.17, 0.01), (-0.085 * s, 0.215, 0.03), (-0.085 * s, 0.25, 0.05)]), [0.013, 0.012, 0.009], IRON, 6, 0.95)
        m.move(start, turn(UP, 0.5 * s) @ turn((1, 0, 0), 1.40), (s * 0.10, 0.065, -0.14 + 0.05 * s))


@piece("drop_boots", held=True)
def drop_boots(m):
    for s in (-1, 1):
        start = m.mark()
        m.lathe([(0.062, 0.07), (0.060, 0.16), (0.072, 0.29), (0.078, 0.33)], CLOTH, 12, tint=LEATHER, cap=False)
        m.lathe([(0.0001, 0.31), (0.070, 0.315)], CLOTH, 12, tint=LEATHER * 0.2, cap=False)
        m.block((-0.055, 0.0, -0.075), (0.055, 0.095, 0.17), mat=CLOTH, tint=LEATHER, bevel=0.03, rough=0, chip=0)
        m.block((-0.060, 0.0, -0.080), (0.060, 0.022, 0.178), mat=CLOTH, tint=LEATHER * 0.45, bevel=0.006, rough=0, chip=0)
        m.block((-0.052, 0.10, 0.045), (0.052, 0.31, 0.092), mat=IRON, tint=1.1, bevel=0.018, rough=0, chip=0)
        m.rod(ring_path(0.081, 0.325, 14), 0.009, BRONZE, 5, 1.1, cap=False)
        m.move(start, turn(UP, 0.28 * s), (s * 0.095, 0, 0.05 * s))


@piece("drop_amulet", held=True)
def drop_amulet(m):
    a = np.linspace(0.35, 2 * math.pi - 0.35, 30)
    wobble = 0.014 * np.sin(a * 5)
    m.rod(np.column_stack([(0.155 + wobble) * np.sin(a), np.full(30, 0.012), -(0.175 + wobble) * np.cos(a) + 0.03]) * np.array([1, 1, -1]), 0.0085, GOLD, 5, 1.0)
    m.lathe([(0.066, 0.0), (0.070, 0.016), (0.052, 0.026), (0.048, 0.018), (0.0001, 0.018)], GOLD, 14, centre=(0, 0.002, 0.185), cap=False)
    m.lathe([(0.044, 0.018), (0.030, 0.042), (0.0001, 0.050)], GLOW, 9, centre=(0, 0.002, 0.185), tint=np.array([0.20, 0.75, 1.10]), cap=False)


@piece("drop_ring", held=True)
def drop_ring(m):
    start = m.mark()
    m.rod(ring_path(0.082, 0, 26), 0.017, GOLD, 8, 1.0, cap=False)
    m.lathe([(0.030, 0.0), (0.038, 0.014), (0.026, 0.026)], GOLD, 8, centre=(0, 0, 0), cap=False)
    m.move(start, turn((1, 0, 0), 1.05), (0, 0.082, 0))
    m.lathe([(0.0001, -0.036), (0.032, 0.0), (0.0001, 0.036)], GLOW, 7, centre=(0, 0.172, 0.035), tint=np.array([1.3, 0.22, 0.16]), cap=False)


@piece("coins", variants=3, held=True)
def coins(m):
    """A spill of gold."""
    r = m.rng
    for i in range(22):
        a, d = r.uniform(0, 2 * math.pi), 0.17 * math.sqrt(r.uniform())
        start = m.mark()
        m.lathe([(0.0001, 0.0), (0.034, 0.0), (0.036, 0.005), (0.034, 0.010), (0.026, 0.0085), (0.0001, 0.0085)], GOLD, 9, tint=r.uniform(0.8, 1.15), cap=False)
        lean = turn((math.cos(a * 3), 0, math.sin(a * 3)), r.uniform(0, 0.45))
        m.move(start, lean, (d * math.sin(a), 0.004 + 0.055 * (1 - d / 0.17) * r.uniform(0.2, 1.0), d * math.cos(a)))


@piece("life_drop", held=True)
def life_drop(m):
    """A drop of life: a shard of red glass."""
    crystal(m, (0, 0.10, 0), 0.24, np.array([1.5, 0.10, 0.07]), 1, 0.0)
