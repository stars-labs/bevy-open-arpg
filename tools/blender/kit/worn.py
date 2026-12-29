"""What shows on a body when it is worn, and what loot looks like on the ground.

A crown has its origin in the middle of the head, y up, the face towards +z. A shoulder
piece has it in the left shoulder joint, +x away from the body; turned around it fits
the right one. A bracer has it in the wrist, y towards the fingers, +z on the back of the
hand; a greave in the ankle, y up, +z in front. The game fits both to the limb. What lies on
the ground stands on y = 0 and is larger than life: from the game's camera a true ring
cannot be seen.
"""

import math

import numpy as np

from arms import EMBER, crystal
from pieces import piece
from shapes import BONE, BRONZE, CLOTH, GLOW, GOLD, IRON, STEEL, UP, turn, unit
from smith import BLOOD, HOLY, RUST, STORM, STRAP, WRAP, band, bead, bezel, crack, cuff, gem, great_helm, plate, rim, shell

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


@piece("crown_circlet", held=True)
def crown_circlet(m):
    """Plain iron with a stone of ash over the brow."""
    start = m.mark()
    band(m, 0.132, 0.056, IRON, 1.6)
    for k in (-4, -3, -2, -1, 1, 2, 3, 4):
        a = math.radians(k * 24)
        bead(m, (math.sin(a) * 0.140, 0.028, math.cos(a) * 0.154), 0.0100, GOLD)
    bezel(m, (0, 0.034, 0.157), 0.025)
    bead(m, (0, 0.034, 0.157), 0.025, BONE, np.array([0.55, 0.55, 0.58]), 14)
    m.move(start, offset=(0, 0.052, 0))


@piece("crown_hunger", held=True)
def crown_hunger(m):
    """Its points are teeth, and they bend inwards."""
    start = m.mark()
    band(m, 0.130, 0.040, GOLD, 0.75, BRONZE)
    n = 15
    for i in range(n):
        a = i / n * 2 * math.pi
        front = max(math.cos(a), 0.0)
        long = (0.115 if i % 2 == 0 else 0.078) + 0.060 * front**3
        d = np.array([math.sin(a), 0, math.cos(a) * 1.12])
        base = d * 0.128 + UP * 0.030
        m.rod(np.array([base, base + d * 0.022 + UP * long * 0.45, base + d * 0.006 + UP * long * 0.8, base - d * 0.030 + UP * long]), [0.0155, 0.0135, 0.0085, 0.001], BONE, 9, np.array([1.15, 1.05, 0.88]))
        m.lathe([(0.019, 0.0), (0.020, 0.012), (0.016, 0.020)], BRONZE, 10, base - UP * 0.002, tint=1.0, cap=False)
    # A second row looks down.
    for i in (-4, -3, -2, 2, 3, 4):
        a = math.radians(i * 13)
        d = np.array([math.sin(a), 0, math.cos(a) * 1.12])
        base = d * 0.130 + UP * 0.006
        long = 0.066 - 0.009 * abs(i)
        m.rod(np.array([base, base - UP * long * 0.5 + d * 0.006, base - UP * long]), [0.010, 0.007, 0.001], BONE, 8, np.array([1.1, 1.0, 0.84]))
    bezel(m, (0, 0.012, 0.158), 0.021)
    gem(m, (0, 0.012, 0.160), 0.021, BLOOD, 1.25)
    m.move(start, offset=(0, 0.055, 0))


@piece("helm_unburnt", held=True)
def helm_unburnt(m):
    """A closed helm; the fire is still in its cracks."""
    great_helm(m, np.array([1.0, 0.86, 0.80]), BRONZE, EMBER)
    r = np.random.default_rng(4)
    for a0, y0, way in ((38, 0.150, -1), (-30, 0.140, -1), (48, -0.03, -1), (-46, -0.045, -1), (12, 0.12, -1), (70, 0.10, -1)):
        pts = []
        a, y = a0, y0
        for _ in range(6):
            t = math.radians(a)
            k = 1.0 if y < 0.07 else math.sqrt(max(1 - ((y - 0.07) / 0.115) ** 2, 0.05))
            pts.append((math.sin(t) * 0.122 * k, y, (math.cos(t) * 0.138 + 0.010 * max(math.cos(t), 0)) * k))
            a += r.uniform(-9, 9)
            y += way * r.uniform(0.012, 0.022)
        crack(m, pts, 0.0042, EMBER)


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


def small_lames(m, mat, tint, trim, count=3):
    lames(m, [(0.106 - 0.007 * i, 0.120 - 0.013 * i, 0.114 - 0.007 * i) for i in range(count)], mat, tint, trim)


@piece("pauldron_rust", held=True)
def pauldron_rust(m):
    """Two plates that have seen better days."""
    small_lames(m, IRON, RUST * 1.15, BRONZE, 2)


@piece("pauldron_aegis", held=True)
def pauldron_aegis(m):
    """A dented shield with a sun on each shoulder."""
    small_lames(m, STEEL, 1.05, GOLD)
    start = m.mark()
    for i in range(16):
        a = i / 16 * 2 * math.pi
        d = np.array([math.sin(a), 0, math.cos(a)])
        long = 0.088 if i % 2 == 0 else 0.064
        m.rod(np.array([d * 0.030, d * 0.052, d * long]), [0.010, 0.008, 0.001], GOLD, 5, 1.05)
    m.lathe([(0.036, -0.004), (0.036, 0.008), (0.026, 0.014)], GOLD, 20, tint=1.0, cap=False)
    m.lathe([(0.027, 0.012), (0.016, 0.019), (0.0001, 0.021)], GLOW, 16, tint=HOLY, cap=False)
    m.move(start, turn((0, 0, 1), -0.62), (0.058, 0.112, 0))


@piece("pauldron_thorn", held=True)
def pauldron_thorn(m):
    """Thorns that grow outward."""
    small_lames(m, IRON, np.array([1.05, 0.98, 0.98]), BRONZE)
    r = m.rng
    for i in range(7):
        s = (i - 3) / 3
        base = np.array([0.012 + 0.030 * (i % 2), 0.116 * math.cos(s * 1.1), 0.120 * math.sin(s * 1.1)])
        way = unit(np.array([0.30 + 0.25 * (i % 2), math.cos(s * 0.9), 1.1 * math.sin(s * 0.9)]))
        long = 0.150 - 0.055 * abs(s) + r.uniform(-0.012, 0.012)
        m.rod(np.array([base, base + way * long * 0.45, base + way * long + np.array([0.018, 0, 0])]), [0.0165, 0.0105, 0.0008], IRON, 7, 1.35)


# ---- forearms and shins

WRIST = (0, -0.125, 0)
ANKLE = (0, -0.085, 0)


@piece("bracer_wraps", held=True)
def bracer_wraps(m):
    """Cloth wound around leather."""
    start = m.mark()
    shell(m, [(-0.060, 0.060, 0.054), (0.02, 0.052, 0.046), (0.10, 0.045, 0.039), (0.13, 0.043, 0.037)], CLOTH, STRAP * 2, square=2.1, count=24)
    t = np.linspace(0, 1, 110)
    a = t * 2 * math.pi * 6.5
    y = -0.050 + t * 0.185
    w = np.interp(y, [-0.06, 0.02, 0.10, 0.14], [0.0635, 0.0555, 0.0485, 0.0465])
    m.rod(np.column_stack([w * np.sin(a), y + 0.006 * np.sin(a + 0.7), w * 0.89 * np.cos(a)]), 0.0125, CLOTH, 5, WRAP)
    m.rod(np.array([(0.036, 0.00, 0.052), (0.054, -0.04, 0.068), (0.046, -0.095, 0.072), (0.058, -0.135, 0.064)]), [0.008, 0.010, 0.009, 0.003], CLOTH, 5, WRAP)
    m.move(start, offset=WRIST)


@piece("bracer_iron", held=True)
def bracer_iron(m):
    start = m.mark()
    cuff(m, IRON, 1.7, BRONZE)
    m.rod(np.array([(0, -0.058, 0.066), (0, 0.01, 0.053), (0, 0.078, 0.040)]), [0.0085, 0.0075, 0.006], BRONZE, 7)
    for k in (-1, 1):
        bead(m, (k * 0.046, -0.030, 0.047), 0.0095, GOLD)
    m.move(start, offset=WRIST)


@piece("bracer_storm", held=True)
def bracer_storm(m):
    """Lightning lives in the seams of the steel."""
    start = m.mark()
    cuff(m, STEEL, np.array([0.60, 0.66, 0.78]), GOLD)
    for x0, x1 in ((-0.012, -0.040), (0.012, 0.036), (0.0, -0.004)):
        crack(m, [(x0, -0.050, 0.067), (x0 * 1.6 + 0.010, -0.015, 0.062), (x0 * 0.6 - 0.008, 0.018, 0.055), (x1 * 0.5 + 0.007, 0.052, 0.049), (x1 * 0.4, 0.078, 0.044)], 0.0062, STORM)
    bezel(m, (0, 0.110, 0.038), 0.019)
    gem(m, (0, 0.110, 0.040), 0.019, STORM)
    m.move(start, offset=WRIST)


@piece("bracer_bell", held=True)
def bracer_bell(m):
    """Small bells hang from the cuff."""
    start = m.mark()
    cuff(m, BRONZE, 1.9, GOLD)
    for i in range(5):
        a = math.radians(-64 + 32 * i)
        at = np.array([math.sin(a) * 0.078, -0.088, math.cos(a) * 0.070])
        k = 0.022
        m.lathe([(k * 1.05, -k * 1.1), (k * 0.98, -k * 0.95), (k * 0.72, -k * 0.35), (k * 0.60, k * 0.25), (k * 0.36, k * 0.60), (0.0002, k * 0.70)], GOLD, 12, at, tint=1.0, cap=False)
        bead(m, at - UP * k * 1.15, k * 0.30, IRON, 1.2, 6)
    m.lathe([(0.0475, 0.036), (0.0565, 0.044), (0.0565, 0.064), (0.0475, 0.072)], GLOW, 28, (0, 0, 0), tint=HOLY * 0.75, cap=False)
    m.move(start, offset=WRIST)


SHIN = [(0.105, 0.052, 0.060), (0.190, 0.059, 0.069), (0.292, 0.069, 0.080)]


def greave(m, mat, tint, trim):
    """A plate before the shin that ends in a raised knee."""
    plate(m, SHIN, -86, 86, 0.008, mat, tint, 22, (trim, 0.0058))
    plate(m, [(0.300, 0.060, 0.074), (0.345, 0.055, 0.080), (0.385, 0.030, 0.066)], -70, 70, 0.009, mat, tint, 18, (trim, 0.0052))
    m.rod(np.array([(0, 0.108, 0.062), (0, 0.190, 0.072), (0, 0.292, 0.083), (0, 0.350, 0.090), (0, 0.392, 0.072)]), [0.0075, 0.0085, 0.0100, 0.0085, 0.002], trim, 7)
    for y in (0.150, 0.245):
        w = np.interp(y, [row[0] for row in SHIN], [row[1] for row in SHIN])
        shell(m, [(y - 0.011, w - 0.004, w + 0.002), (y + 0.011, w - 0.003, w + 0.003)], CLOTH, STRAP, square=2.1, count=24)


@piece("greave_leather", held=True)
def greave_leather(m):
    """A pilgrim's boot: soft leather held by straps."""
    start = m.mark()
    leather = np.array([0.150, 0.082, 0.048])
    shell(m, [(0.085, 0.048, 0.054), (0.13, 0.049, 0.055), (0.19, 0.055, 0.061), (0.300, 0.066, 0.072)], CLOTH, leather, square=2.1, count=26)
    rim(m, 0.300, 0.066, 0.072, 0.0105, CLOTH, leather * 1.6)
    for y in (0.112, 0.196, 0.262):
        k = np.interp(y, [0.085, 0.13, 0.19, 0.30], [0.048, 0.049, 0.055, 0.066]) + 0.003
        shell(m, [(y - 0.012, k, k + 0.006), (y + 0.012, k + 0.001, k + 0.007)], CLOTH, STRAP, square=2.1, count=26)
        bead(m, ((k + 0.004) * math.sin(0.55), y, (k + 0.012) * math.cos(0.55)), 0.0100, BRONZE, 1.2)
    m.move(start, offset=ANKLE)


@piece("greave_iron", held=True)
def greave_iron(m):
    start = m.mark()
    greave(m, IRON, 1.7, BRONZE)
    m.move(start, offset=ANKLE)


@piece("greave_cinder", held=True)
def greave_cinder(m):
    """Iron that never cooled."""
    start = m.mark()
    greave(m, IRON, np.array([1.55, 1.30, 1.20]), BRONZE)
    for pts in ([(0.020, 0.275, 0.081), (0.030, 0.235, 0.073), (0.016, 0.205, 0.074), (0.028, 0.170, 0.065), (0.018, 0.130, 0.064)], [(-0.032, 0.260, 0.071), (-0.022, 0.215, 0.073), (-0.036, 0.180, 0.060), (-0.024, 0.140, 0.062)], [(0.010, 0.375, 0.070), (0.022, 0.345, 0.078), (0.012, 0.310, 0.079)]):
        crack(m, pts, 0.0068, EMBER)
    m.move(start, offset=ANKLE)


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
