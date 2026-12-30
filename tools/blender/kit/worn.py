"""What shows on a body when it is worn, and what loot looks like on the ground.

Every `crown_*` goes around the head: y up, the face towards +z, the band that holds it at
y = 0, where it is `HEAD` wide and deep inside; the game fits it to the head. Every `helm_*`
closes over the head, which is not seen any more; its origin is the middle of the head. A
shoulder piece has it in the left shoulder joint, +x away from the body, for an arm that hangs
down, and so have its plates on the arm (`*_arm`); turned around they fit the right one. A
bracer has it in the wrist, y towards the fingers, +z on the back of the hand; a greave in the
ankle, y up, +z in front, with the rest of the boot beside it: `*_foot` from the ankle and
`*_toe` from the ball of the foot on. The game fits them to the limb. What lies on the ground
stands on y = 0 and is larger than life: from the game's camera a true ring cannot be seen.
"""

import math

import numpy as np

from arms import EMBER, crystal
from pieces import piece
from shapes import BONE, BRONZE, CLOTH, COALS, GLOW, GOLD, IRON, STEEL, UP, turn, unit
from smith import (ANKLE, BALL, BLOOD, HOLY, RUST, STORM, STRAP, WRAP, band, bead, bezel, crack, cuff, gem, great_helm, over, plate, rim, rivets,
                   sabaton, sabaton_tip, shell, shoe, spaulder, strap, tip)

LEATHER = np.array([0.24, 0.15, 0.10])
CANDLE = np.array([1.5, 1.05, 0.45])
# Half the width and half the depth of the room for a head in every crown.
HEAD = (0.120, 0.136)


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
        path = np.column_stack([(0.142 + wave) * np.sin(a) * 0.92, 0.014 * np.cos(a * 4 + k * 2.1), (0.142 + wave) * np.cos(a) * 1.06])
        m.rod(path, 0.0105, IRON, 6, 1.0, cap=False)
    for i in range(13):
        a = i / 13 * 2 * math.pi + r.uniform(-0.08, 0.08)
        out = np.array([math.sin(a) * 0.92, 0, math.cos(a) * 1.06])
        front = max(math.cos(a), 0.0)
        long = 0.085 + 0.095 * front ** 2 + r.uniform(0, 0.02)
        base = out * 0.145 + UP * 0.003
        m.rod(np.array([base, base + out * 0.022 + UP * long * 0.5, base + out * 0.018 + UP * long]), [0.013, 0.009, 0.001], BRONZE, 6, 1.1)
    m.lathe([(0.0001, -0.026), (0.017, 0.0), (0.0001, 0.026)], GLOW, 7, centre=(0, 0.030, 0.166), tint=EMBER, cap=False)


@piece("crown_halo", held=True)
def crown_halo(m):
    """The wheel of rays that stands behind the heads of saints. A slim band carries it, and
    below it is open for the neck."""
    start = m.mark()
    band(m, 0.131, 0.034, GOLD, 1.0, BRONZE)
    bezel(m, (0, 0.017, 0.154), 0.019)
    gem(m, (0, 0.017, 0.155), 0.019, HOLY, 1.2)
    m.move(start, offset=(0, -0.017, 0))
    start, half = m.mark(), math.radians(126)
    around = lambda r, a: np.column_stack([r * np.sin(a), r * np.cos(a), np.zeros(np.size(a))])
    sweep = np.linspace(-half, half, 44)
    for r, thick, mat, tint in ((0.205, 0.0105, GOLD, 1.0), (0.150, 0.0070, GOLD, 1.0), (0.178, 0.0042, GLOW, CANDLE * 0.8)):
        m.rod(around(r, sweep), thick, mat, 7, tint)
    for i, a in enumerate(np.linspace(-half, half, 21)):
        long = (0.092 if i % 2 == 0 else 0.046) * (1.0 - 0.25 * abs(a) / half)
        m.rod(around(np.array([0.146, 0.205, 0.205 + long]), np.full(3, a)), [0.0055, 0.0085, 0.0010], GOLD, 6, 1.05)
    for a in (-half, half):
        for r in (0.150, 0.205):
            bead(m, around(r, a)[0], 0.0145, GOLD)
    m.move(start, offset=(0, 0.072, -0.178))
    for s in (-1, 1):
        m.rod(np.array([(s * 0.052, 0.0, -0.135), (s * 0.088, 0.004, -0.160), (s * 0.121, -0.016, -0.178)]), [0.0080, 0.0075, 0.0070], BRONZE, 7)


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
    m.move(start, offset=(0, -0.028, 0))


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
    m.move(start, offset=(0, -0.020, 0))


@piece("helm_unburnt", held=True)
def helm_unburnt(m):
    """A closed helm; the fire is still in its cracks. Two plates go around the neck."""
    burnt = np.array([1.0, 0.86, 0.80])
    great_helm(m, burnt, BRONZE, EMBER)
    for y, wide, deep, flare in ((-0.146, 0.092, 0.104, 0.010), (-0.182, 0.098, 0.110, 0.022)):
        shell(m, [(y - 0.044, wide + flare, deep + flare), (y - 0.018, wide + flare * 0.4, deep + flare * 0.4), (y, wide, deep)], IRON, burnt * 0.8, count=52)
        rim(m, y - 0.044, wide + flare, deep + flare, 0.0060, BRONZE)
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


def pauldron(name, mat, tint, trim, lames=2, **cap):
    """A cap over the shoulder and, as `*_arm`, plates that go with the arm. What follows is
    put on the cap."""

    def on(finish):
        def whole(m):
            edge = spaulder(m, 0.0, 5.0, mat, tint, trim, **{"point": 0.7, "keel": 0.007, **cap})
            finish(m, edge)

        def arm(m):
            for i in range(lames):
                s = 4.5 + 1.75 * i
                spaulder(m, s, s + 2.4, mat, tint, trim, out=-0.004 - 0.002 * i, point=0.4, keel=0.005, wide=78 - 5 * i, dent=cap.get("dent", 0.0))
                rivets(m, [(s + 1.9, k * (68 - 5 * i)) for k in (-1, 1)], mat=trim, out=0.002 - 0.002 * i)
            strap(m, -0.118 - 0.056 * (lames - 1), 0.086, 0.082)

        whole.__doc__, arm.__doc__ = finish.__doc__, f"The part of `{name}` on the arm."
        piece(name, held=True)(whole)
        piece(f"{name}_arm", held=True)(arm)
        return finish

    return on


@pauldron("pauldron_bronze", IRON, 1.0, BRONZE)
def pauldron_bronze(m, edge):
    """Three plates with a beaded rim."""
    for at in edge[2:-2:3]:
        bead(m, at, 0.0085, BRONZE, 1.0, 7, 5)
    rivets(m, [(1.0, k) for k in (-58, -30, 30, 58)])


@pauldron("pauldron_saint", STEEL, 0.95, GOLD, out=0.004, wide=88)
def pauldron_saint(m, edge):
    """High plates with a comb of rays and a lit seam."""
    for i in range(9):
        a = math.radians((i - 4) * 15)
        at, way = (v[0] for v in over(0.55, a, 0.002))
        long = (0.118 if i % 2 == 0 else 0.076) - 0.012 * abs(i - 4)
        up = unit(way + (-0.16, 0.35, 0))
        m.rod(np.array([at, at + up * long * 0.6, at + up * long]), [0.0085, 0.0070, 0.0008], GOLD, 6)
    a = np.radians(np.linspace(-70, 70, 25))
    m.rod(over(4.35, a, 0.009)[0], 0.0042, GLOW, 5, CANDLE * 0.8)
    m.rod(over(4.05, a, 0.007)[0], 0.0036, GOLD, 5)


@pauldron("pauldron_rust", IRON, RUST * 1.1, IRON, lames=1, point=0.0, keel=0.0, dent=0.0016)
def pauldron_rust(m, edge):
    """Two plates that have seen better days."""
    rivets(m, [(4.4, k) for k in (-60, -20, 40)], 0.0075, IRON, RUST)


@pauldron("pauldron_aegis", STEEL, 1.0, GOLD)
def pauldron_aegis(m, edge):
    """A dented shield with a sun on each shoulder."""
    start = m.mark()
    m.lathe([(0.052, -0.012), (0.054, 0.000), (0.047, 0.005), (0.040, 0.004)], STEEL, 28, tint=0.8, cap=False)
    for i in range(16):
        a = i / 16 * 2 * math.pi
        d = np.array([math.sin(a), 0, math.cos(a)])
        long = 0.074 if i % 2 == 0 else 0.054
        m.rod(np.array([d * 0.026 + UP * 0.006, d * 0.044 + UP * 0.007, d * long - UP * 0.004]), [0.0085, 0.0065, 0.001], GOLD, 5)
    m.lathe([(0.031, 0.000), (0.031, 0.011), (0.024, 0.016)], GOLD, 24, tint=1.0, cap=False)
    m.lathe([(0.025, 0.014), (0.015, 0.021), (0.0001, 0.023)], GLOW, 16, tint=HOLY, cap=False)
    at, way = (v[0] for v in over(3.1, 0.0, 0.010))
    m.move(start, turn((0, 0, 1), math.atan2(way[1], way[0]) - math.pi / 2), at)


@pauldron("pauldron_thorn", IRON, np.array([1.0, 0.94, 0.94]), IRON)
def pauldron_thorn(m, edge):
    """Thorns that grow outward."""
    r = m.rng
    for row, (s, count, high) in enumerate(((1.4, 5, 0.128), (2.9, 4, 0.096), (4.2, 5, 0.060))):
        for i in range(count):
            a = math.radians((i - (count - 1) / 2) * (30 if count == 5 else 34))
            at, way = (v[0] for v in over(s, a, -0.002))
            long = high * (1 - 0.22 * abs(math.sin(a))) + r.uniform(-0.010, 0.010)
            bent = at + way * long * 0.45 + UP * long * 0.05
            m.rod(np.array([at, at + way * long * 0.2, bent, at + way * long * 0.8 + UP * long * 0.30]), [0.0150, 0.0105, 0.0072, 0.0006], IRON, 7, 1.25 - 0.1 * row)


# ---- forearms and shins

WRIST = (0, -0.125, 0)
SHIN_END = (0, -0.085, 0)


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
PILGRIM = np.array([0.150, 0.082, 0.048])
CINDER = np.array([1.55, 1.30, 1.20])


def boot(name, foot, toe):
    """The parts of a boot below the ankle: `foot` hangs on the heel, `toe` on the ball."""
    for part, build, at in (("foot", foot, (0, -ANKLE, 0)), ("toe", toe, (0, -BALL[1], -BALL[0]))):

        def made(m, build=build, at=at):
            start = m.mark()
            build(m)
            m.move(start, offset=at)

        piece(f"{name}_{part}", held=True)(made)


def armoured(leather, tint, under=(CLOTH, 0.42)):
    """Heel and toe of a boot under plates of iron."""

    def foot(m):
        shoe(m, leather, under)
        sabaton(m, IRON, tint, BRONZE)

    def toe(m):
        tip(m, leather, under)
        sabaton_tip(m, IRON, tint, BRONZE)

    return foot, toe


def greave(m, mat, tint, trim):
    """A plate before the shin that ends in a raised knee."""
    plate(m, SHIN, -86, 86, 0.008, mat, tint, 22, (trim, 0.0058))
    plate(m, [(0.300, 0.060, 0.074), (0.345, 0.055, 0.080), (0.385, 0.030, 0.066)], -70, 70, 0.009, mat, tint, 18, (trim, 0.0052))
    m.rod(np.array([(0, 0.108, 0.062), (0, 0.190, 0.072), (0, 0.292, 0.083), (0, 0.350, 0.090), (0, 0.392, 0.072)]), [0.0075, 0.0085, 0.0100, 0.0085, 0.002], trim, 7)
    for y in (0.150, 0.245):
        w = np.interp(y, [row[0] for row in SHIN], [row[1] for row in SHIN])
        shell(m, [(y - 0.011, w - 0.004, w + 0.002), (y + 0.011, w - 0.003, w + 0.003)], CLOTH, STRAP, square=2.1, count=24)


# Height, half width and half depth of the shaft of a soft boot.
SHAFT = np.array([(0.085, 0.052, 0.060), (0.13, 0.055, 0.064), (0.19, 0.060, 0.070), (0.300, 0.071, 0.082)])


@piece("greave_leather", held=True)
def greave_leather(m):
    """A pilgrim's boot: soft leather held by straps."""
    start = m.mark()
    shell(m, SHAFT, CLOTH, PILGRIM, square=2.1, count=26)
    rim(m, *SHAFT[-1], 0.0105, CLOTH, PILGRIM * 1.6)
    for y in (0.112, 0.196, 0.262):
        wide, deep = (np.interp(y, SHAFT[:, 0], SHAFT[:, i]) + 0.003 for i in (1, 2))
        shell(m, [(y - 0.012, wide, deep), (y + 0.012, wide + 0.001, deep + 0.001)], CLOTH, STRAP, square=2.1, count=26)
        bead(m, ((wide + 0.004) * math.sin(0.55), y, (deep + 0.006) * math.cos(0.55)), 0.0100, BRONZE, 1.2)
    m.move(start, offset=SHIN_END)


boot("greave_leather", lambda m: shoe(m, PILGRIM), lambda m: tip(m, PILGRIM * 0.9))


@piece("greave_iron", held=True)
def greave_iron(m):
    start = m.mark()
    greave(m, IRON, 1.7, BRONZE)
    m.move(start, offset=SHIN_END)


boot("greave_iron", *armoured(STRAP * 1.6, 1.7))


@piece("greave_cinder", held=True)
def greave_cinder(m):
    """Iron that never cooled."""
    start = m.mark()
    greave(m, IRON, CINDER, BRONZE)
    for pts in ([(0.020, 0.275, 0.081), (0.030, 0.235, 0.073), (0.016, 0.205, 0.074), (0.028, 0.170, 0.065), (0.018, 0.130, 0.064)], [(-0.032, 0.260, 0.071), (-0.022, 0.215, 0.073), (-0.036, 0.180, 0.060), (-0.024, 0.140, 0.062)], [(0.010, 0.375, 0.070), (0.022, 0.345, 0.078), (0.012, 0.310, 0.079)]):
        crack(m, pts, 0.0068, EMBER)
    m.move(start, offset=SHIN_END)


boot("greave_cinder", *armoured(STRAP * 1.3, CINDER, (COALS, 1.1)))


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
        side = m.mark()
        spaulder(m, 0.0, 5.0, BRONZE, 0.9, BRONZE, point=0.7, keel=0.007)
        spaulder(m, 4.5, 6.9, BRONZE, 0.9, BRONZE, out=-0.004, point=0.4)
        m.move(side, turn(UP, 0.0 if s > 0 else math.pi), (s * 0.185, 0.350, 0))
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
