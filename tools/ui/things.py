"""Pictures of everything that can be worn, one for each entry of assets/data/loot.ron.

    blender -b --factory-startup -P tools/ui/things.py -- <out dir> [samples] [thing ...]

Weapons and everything that shows on a body (crowns, shoulders, cuffs and greaves) are the
very models of the world's kit; the rest is modelled here after what lies on the ground
(`drop_*` in tools/blender/kit/worn.py), finer, because here it is seen from near. Lengths
in metres, y up, z towards the eye. Every thing is turned, then scaled until it fills its
place. `icons.py` puts them into one picture.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from forge import blade, curve, flat, follow, inset, medallion, ship, spun  # noqa: E402
from studio import WINE, shoot  # noqa: E402
from shapes import BONE, BRONZE, CLOTH, GLOW, GOLD, IRON, STEEL, Mesh, turn, unit  # noqa: E402

import arms  # noqa: E402, F401  (adds its pieces to the kit)
import nature  # noqa: E402
import pieces  # noqa: E402
import worn  # noqa: E402
from smith import BLOOD, ECHO, EMBER, HOLY, LEATHER, RUST, SOUL, STORM, STRAP, WRAP, band, bead, bezel, crack, gem, plate, rim, shell  # noqa: E402

SIDE = 88  # of the place, in pixels of the design
RIM = 5
X, Y, Z = np.eye(3)

THINGS = {}


def thing(name, yaw=0.0, pitch=0.0, roll=0.0, above=None, wide=1.0, big=1.0, shift=(0.0, 0.0)):
    """How it is seen. `above`: only what lies higher counts for the size, the rest runs out
    of the picture. `wide`: how much broader than life, so that a blade is no thread."""

    def keep(build):
        THINGS[name] = (build, yaw, pitch, roll, above, wide, big, shift)
        return build

    return keep


# ---- shapes


def chain(m, points, link=0.021, wire=0.0042, mat=GOLD, tint=1.0):
    """Links along a line, each turned against the last."""
    path = curve(points, 40)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    count = int(run[-1] / (link * 1.35))
    a = np.linspace(0, 2 * math.pi, 13)
    for i in range(count):
        s = (i + 0.5) / count * run[-1]
        at = np.array([np.interp(s, run, path[:, k]) for k in range(3)])
        near = np.array([np.interp(min(s + 0.004, run[-1]), run, path[:, k]) for k in range(3)])
        far = np.array([np.interp(max(s - 0.004, 0), run, path[:, k]) for k in range(3)])
        way = unit(near - far)
        side = unit(np.cross(way, Z if i % 2 else Z + 0.9 * np.cross(way, Z)))
        if i % 2:
            side = unit(np.cross(way, side))
        o = at + np.outer(np.cos(a) * link, way) + np.outer(np.sin(a) * link * 0.62, side)
        m.rod(o, wire, mat, 5, tint, cap=False)


def small(m, at, build, *args, **named):
    """Work of forge.py, which counts in pixels: here a pixel is a millimetre."""
    start = m.mark()
    build(m, *args, **named)
    m.move(start, np.eye(3) * 0.001, at)


def skull(m, at, size, spin=0.0, tint=1.0):
    """A dead man's head: a ball pushed in and out until it is one, with teeth."""
    start = m.mark()
    rows, count = 72, 96
    v = np.linspace(-math.pi / 2 + 0.02, math.pi / 2 - 0.02, rows)[:, None]
    u = -np.arange(count) / count * 2 * math.pi + math.pi / 2
    d = np.stack([np.cos(v) * np.cos(u), np.sin(v) * np.ones(count), np.cos(v) * np.sin(u)], -1)
    x, y, z = np.moveaxis(d, -1, 0)

    def lump(cx, cy, wide, high, front=True):
        g = np.exp(-(((np.abs(x) - cx) / wide) ** 2) - ((y - cy) / high) ** 2)
        return g * np.clip(z * 3, 0, 1) if front else g

    r = 1 / np.sqrt((x / 0.80) ** 2 + (y / np.where(y > 0, 0.86, 1.06)) ** 2 + (z / 0.98) ** 2)
    # Below the cheeks the face grows narrow and flat.
    low = np.clip(-(y + 0.18) / 0.5, 0, 1)
    r = r * (1 - 0.24 * low * np.abs(x) / 0.8) * np.where(z < 0, 1 - 0.42 * low, 1)
    r = r + 0.085 * lump(0.30, 0.15, 0.24, 0.10) + 0.10 * lump(0.60, -0.24, 0.17, 0.12) + 0.05 * lump(0.0, -0.58, 0.32, 0.16) - 0.10 * lump(0.62, 0.10, 0.12, 0.22)
    eye = lump(0.335, -0.075, 0.185, 0.150)
    nose = lump(0.0, -0.335, 0.085 + 0.05 * np.clip(-(y + 0.33) * 4, -0.6, 1), 0.125)
    r = r - 0.40 * eye**0.8 - 0.26 * nose
    p = d * r[..., None]
    tint = np.broadcast_to(np.asarray(tint, float), (3,))
    dark = np.clip(1 - 1.05 * np.maximum(eye, nose) ** 0.7, 0.03, 1)
    f = [(i * count + j, i * count + (j + 1) % count, (i + 1) * count + (j + 1) % count, (i + 1) * count + j) for i in range(rows - 1) for j in range(count)]
    f = np.array([t for a, b, c, e in f for t in ((a, b, c), (a, c, e))])
    q = p.reshape(-1, 3)
    n = np.zeros_like(q)
    face = np.cross(q[f[:, 1]] - q[f[:, 0]], q[f[:, 2]] - q[f[:, 0]])
    if (face * q[f[:, 0]]).sum() < 0:
        f, face = f[:, ::-1], -face
    for k in range(3):
        np.add.at(n, f[:, k], face)
    m.add(q, n, f, BONE, dark.reshape(-1, 1) * tint)
    for k in range(-4, 5):
        a = k * 0.112
        for y0, y1, deep in ((-0.86, -0.71, 0.86), (-1.02, -0.88, 0.80)):
            c = np.array([math.sin(a) * 0.60 * deep / 0.86, 0, math.cos(a) * deep])
            m.lathe([(0.030, y0), (0.041, y0 + 0.03), (0.041, y1 - 0.02), (0.026, y1)], BONE, 9, c, tint=tint * (1.05 - 0.05 * abs(k)), cap=False)
    # The lower jaw.
    t = np.linspace(-1, 1, 21)
    jaw = np.column_stack([0.62 * np.sin(t * 1.45), -1.06 + 0.42 * np.abs(t) ** 3.2, 0.86 * np.cos(t * 1.45) - 0.05])
    m.rod(jaw, 0.105 - 0.030 * np.abs(t), BONE, 10, tint)
    m.move(start, turn(Y, spin) * size * 0.5, np.asarray(at) + Y * size * 0.45)


# Seen from this near, the kit's own skull is too plain.
nature.skull = lambda m, at, size, spin, tint: skull(m, at, size * 1.12, spin, tint)


def kit(name, m):
    """A model of the world's kit."""
    pieces.PIECES[name][0](m)


# ---- weapons: the kit's own


for name_, how in {
    "greatsword": dict(roll=-45, yaw=-16, wide=1.55),
    "greatsword_cinder": dict(roll=-45, yaw=-16, wide=1.45),
    "greatsword_saint": dict(roll=-45, yaw=-16, wide=1.55),
    "bone_bow": dict(roll=-45, yaw=14, wide=1.2, big=1.04),
    "thorn_bow": dict(roll=-45, yaw=14, wide=1.15, big=1.04),
    "horn_bow": dict(roll=-45, yaw=14, wide=1.2, big=1.04),
    "ember_staff": dict(roll=-42, yaw=-20, above=0.30, wide=1.25),
    "sun_staff": dict(roll=-42, yaw=-20, above=0.24, wide=1.1),
    "ember_crozier": dict(roll=-38, yaw=-18, above=0.45, wide=1.1),
    "bone_staff": dict(roll=-40, yaw=-24, above=0.26, wide=1.15),
    "lantern_staff": dict(roll=-26, yaw=-14, above=0.38, wide=1.15),
    "scythe": dict(roll=16, yaw=-10, above=0.18, wide=1.05),
}.items():
    thing(name_, **how)(lambda m, name=name_: kit(name, m))


# ---- helms


@thing("helm_1", yaw=-14, pitch=27)
def circlet(m):
    """Plain iron with a stone of ash over the brow."""
    band(m, 0.130, 0.052, IRON, 2.1)
    for k in range(-4, 5):
        if k == 0:
            continue
        a = math.radians(k * 24)
        at = np.array([math.sin(a) * 0.137, 0.026, math.cos(a) * 0.151])
        bead(m, at, 0.0085, GOLD)
    start = m.mark()
    o = np.array([(0, -0.052), (0.036, 0.0), (0.023, 0.052), (0, 0.092), (-0.023, 0.052), (-0.036, 0.0)])
    follow(m, o, [(0, -0.012), (0, 0.006), (-0.006, 0.014), (-0.012, 0.010)], BRONZE, 1.1)
    flat(m, inset(o, -0.012), 0.010, IRON, 1.2)
    m.move(start, offset=(0, 0.026, 0.146))
    bezel(m, (0, 0.030, 0.156), 0.019)
    bead(m, (0, 0.030, 0.156), 0.019, BONE, np.array([0.55, 0.55, 0.58]), 16)


@thing("helm_2", yaw=-12, pitch=22, wide=1.05)
def diadem(m):
    kit("crown_thorn", m)


@thing("helm_3", yaw=-24, pitch=6)
def halo(m):
    kit("crown_halo", m)


@thing("unburnt", yaw=-24, pitch=10)
def unburnt(m):
    kit("helm_unburnt", m)


@thing("crown_of_hunger", yaw=-12, pitch=20)
def crown_of_hunger(m):
    kit("crown_hunger", m)


# ---- armour for the chest


CHEST = [(0.00, 0.128, 0.092, 0.004, 0.006), (0.05, 0.130, 0.094, 0.006, 0.010), (0.12, 0.140, 0.102, 0.012, 0.014), (0.20, 0.160, 0.116, 0.020, 0.018), (0.28, 0.172, 0.122, 0.022, 0.018),
         (0.34, 0.168, 0.116, 0.016, 0.014), (0.39, 0.140, 0.100, 0.006, 0.008), (0.425, 0.092, 0.078, 0.0, 0.0)]


def cuirass(m, mat, tint, trim, belt=LEATHER, laps=True):
    shell(m, CHEST, mat, tint, count=60)
    shell(m, [(y - 0.004, w * 0.93, d * 0.9) for y, w, d, *_ in CHEST[::-1]], IRON, 0.10, count=40)
    rim(m, 0.427, 0.092, 0.078, 0.0085, trim, dip=0.012)
    # A plate over the belly that follows the ribs.
    plate(m, [(0.055, 0.136, 0.110, 0.006), (0.115, 0.146, 0.120, 0.010), (0.165, 0.156, 0.134, 0.012)], -58, 58, 0.012, mat, tint, 30, (trim, 0.0046))
    if laps:
        for i in range(3):
            y, k = -0.006 - 0.036 * i, 1 + 0.085 * (i + 1)
            plate(m, [(y, 0.130 * k, 0.100 * k), (y - 0.044, 0.139 * k, 0.108 * k)], -76, 76, 0.008, mat, np.asarray(tint) * 0.6, 30)
            plate(m, [(y - 0.040, 0.1405 * k, 0.1095 * k), (y - 0.047, 0.142 * k, 0.111 * k)], -76, 76, 0.010, trim, 0.9, 30)
    shell(m, [(-0.014, 0.133, 0.099, 0.006, 0.006), (0.020, 0.134, 0.100, 0.006, 0.006)], CLOTH, belt, count=48)
    start = m.mark()
    o = np.array([(-0.024, -0.021), (0.024, -0.021), (0.024, 0.021), (-0.024, 0.021)])
    follow(m, o, [(0, -0.004), (0, 0.006), (-0.004, 0.010), (-0.010, 0.006)], trim, 1.1)
    m.move(start, offset=(0, 0.003, 0.113))
    for s in (-1, 1):
        for y, w, z in ((0.33, 0.118, 0.106), (0.24, 0.135, 0.108)):
            bead(m, (s * w, y, z), 0.0075, trim)


def shoulders(m, build, out=0.176, up=0.350, lean=0.30, size=1.0):
    """The kit's shoulder piece on both sides."""
    for s in (-1, 1):
        start = m.mark()
        build(m)
        tilt = turn(Z, -s * lean)
        m.move(start, tilt @ turn(Y, 0.0 if s > 0 else math.pi) * size, (s * out, up, 0.012))


@thing("chest_1", yaw=-20, pitch=9)
def rustplate(m):
    cuirass(m, IRON, RUST * 1.3, BRONZE)
    shoulders(m, lambda m: kit("pauldron_rust", m), size=0.74)


@thing("chest_2", yaw=-18, pitch=10)
def mantle(m):
    """What shows on the body are its shoulders."""
    cuirass(m, CLOTH, LEATHER, BRONZE, STRAP, laps=False)
    shoulders(m, lambda m: kit("pauldron_bronze", m), out=0.166, up=0.352, size=1.18)
    chain(m, [(-0.13, 0.36, 0.085), (0.0, 0.265, 0.165), (0.13, 0.36, 0.085)], 0.013, 0.003, BRONZE)
    small(m, (0, 0.255, 0.146), medallion, 0, 0, 40, 4)
    for s in (-1, 1):
        m.rod(np.array([(s * 0.05, 0.40, 0.085), (s * 0.075, 0.30, 0.125), (s * 0.085, 0.16, 0.118), (s * 0.08, 0.02, 0.100)]), 0.0085, CLOTH, 6, STRAP)


def sun(m, at, r, rays=16, eye=GLOW, tint=HOLY, z=0.0):
    for i in range(rays):
        long = 1000 * r * (1.0 if i % 2 == 0 else 0.70)
        small(m, np.asarray(at) + Z * z, spun, 0, 0, 360 / rays * i + 90, blade, 400 * r, long, 210 * r, 0, GOLD, 1.0, 90 * r)
    start = m.mark()
    a = np.arange(28) / 28 * 2 * math.pi
    loops = [np.column_stack([k * r * np.cos(a), k * r * np.sin(a), np.full(28, h * r + z)]) for k, h in ((0.46, -0.05), (0.46, 0.10), (0.38, 0.16), (0.30, 0.10))]
    m.rings(loops, GOLD, 1.0, cap=False, hard=0.7)
    m.move(start, offset=at)
    gem(m, np.asarray(at) + Z * (z + r * 0.06), r * 0.30, tint, sides=10)


@thing("chest_3", yaw=-18, pitch=9)
def saintplate(m):
    cuirass(m, STEEL, 1.0, GOLD, WRAP)
    shoulders(m, lambda m: kit("pauldron_saint", m), out=0.160, up=0.345, size=1.12)
    sun(m, (0, 0.265, 0.156), 0.070)


@thing("aegis_saint", yaw=16, pitch=9)
def aegis(m):
    cuirass(m, STEEL, np.array([1.05, 1.02, 0.95]), GOLD, WRAP)
    shoulders(m, lambda m: kit("pauldron_aegis", m), size=0.87)
    sun(m, (0, 0.250, 0.158), 0.118, 24)
    # A gorget that stands up around the neck.
    plate(m, [(0.415, 0.100, 0.088), (0.485, 0.118, 0.102)], -150, 150, 0.010, STEEL, 1.0, 40, (GOLD, 0.006))
    r = np.random.default_rng(3)
    for _ in range(9):
        a, y = math.radians(r.uniform(-60, 60)), r.uniform(0.18, 0.36)
        at = np.array([math.sin(a) * 0.17, y, math.cos(a) * 0.135])
        m.rod(np.array([at, at + (r.uniform(-0.02, 0.02), 0.012, 0.002), at + (r.uniform(-0.03, 0.03), 0.026, 0.0)]), 0.0022, IRON, 5, 0.1)


@thing("thornmail", yaw=-18, pitch=9)
def thornmail(m):
    cuirass(m, IRON, np.array([1.05, 0.98, 0.98]), BRONZE, STRAP)
    shoulders(m, lambda m: kit("pauldron_thorn", m), size=0.87)
    r = np.random.default_rng(8)
    dark = np.array([1.35, 1.12, 1.0])
    for turn_ in range(3):
        a = np.linspace(-1.35, 1.35, 26)
        y = 0.215 + 0.062 * turn_ - 0.02 + 0.020 * np.sin(a * 4 + turn_ * 2.2)
        grow = np.interp(y, [c[0] for c in CHEST], [c[1] for c in CHEST])
        path = np.column_stack([np.sin(a) * (grow + 0.012), y, np.cos(a) * (grow * 0.72 + 0.034)])
        m.rod(path, 0.0092, IRON, 6, dark * 1.5)
        for i in range(2, 24, 3):
            way = unit(np.array([math.sin(a[i]), r.uniform(-0.3, 0.9), math.cos(a[i]) * 1.2]))
            m.rod(np.array([path[i], path[i] + way * 0.03, path[i] + way * r.uniform(0.065, 0.095)]), [0.0110, 0.0068, 0.0006], IRON, 6, dark * 1.9)
    bezel(m, (0, 0.300, 0.172), 0.021, BRONZE)
    gem(m, (0, 0.300, 0.173), 0.021, BLOOD)


# ---- gloves


def hand(m, mat, tint, trim, curl=0.35, laps=True, finger=0.0135):
    """A right hand that points up, its back to the eye."""
    # Its back: broad at the knuckles.
    shell(m, [(0.125, 0.036, 0.024), (0.150, 0.042, 0.026, 0.004), (0.190, 0.049, 0.027, 0.006), (0.222, 0.051, 0.024, 0.004), (0.236, 0.047, 0.018)], mat, tint, square=2.8, count=36)
    for k in range(4):
        x = -0.0355 + 0.0237 * k
        long = (0.098, 0.112, 0.106, 0.084)[k]
        t = np.linspace(0, 1, 13)
        bend = t * curl * 2.2
        y = 0.228 + long * np.cumsum(np.cos(bend)) / 13
        z = 0.004 - long * np.cumsum(np.sin(bend)) / 13
        path = np.column_stack([x * (1 + 0.16 * t), y, z])
        r = finger * np.interp(t, [0, 0.75, 1], [1.0, 0.84, 0.50])
        if laps:
            r = r * np.where(np.arange(13) % 4 < 2, 1.10, 0.90)
        m.rod(path, r, mat, 9, tint)
        bead(m, (x, 0.229, 0.018), 0.0125, trim if laps else mat, tint if not laps else 1.0, 10)
    t = np.linspace(0, 1, 9)
    path = np.array([(0.034, 0.140, 0.004), (0.062, 0.168, 0.006), (0.077, 0.200, 0.002), (0.080, 0.232, -0.010)])
    path = np.column_stack([np.interp(t, np.linspace(0, 1, 4), path[:, k]) for k in range(3)])
    m.rod(path, 0.0155 * np.interp(t, [0, 0.8, 1], [1.0, 0.86, 0.5]) * (np.where(np.arange(9) % 4 < 2, 1.08, 0.92) if laps else 1), mat, 9, tint)


def cuffed(m, name):
    """The kit's cuff at the wrist of a hand."""
    start = m.mark()
    kit(name, m)
    m.move(start, offset=(0, 0.125, 0))


def pair(m, build, apart=0.080, back=0.10, angle=0.30, fall=0.030):
    """Two of them: the left one behind, turned away."""
    start = m.mark()
    build(m, -1)
    m.move(start, turn(Z, angle) @ turn(Y, 0.35) @ np.diag([-1.0, 1.0, 1.0]), (-apart, -fall, -back))
    _flip(m, start)
    start = m.mark()
    build(m, 1)
    m.move(start, turn(Z, -angle * 0.75) @ turn(Y, -0.25), (apart * 0.75, 0, 0))


def _flip(m, start):
    """A mirrored part needs its triangles the other way round."""
    for part in m.parts[start:]:
        part[5] = part[5][:, ::-1]


@thing("gloves_1", yaw=0, pitch=0)
def wraps(m):
    """Cloth wound around leather."""

    def one(m, s):
        hand(m, CLOTH, LEATHER, BRONZE, 0.45, laps=False, finger=0.0128)
        cuffed(m, "bracer_wraps")

    pair(m, one)


@thing("gloves_2")
def gauntlets(m):
    def one(m, s):
        hand(m, IRON, 2.3, BRONZE)
        cuffed(m, "bracer_iron")

    pair(m, one)


@thing("stormgrasp")
def stormgrasp(m):
    def one(m, s):
        hand(m, STEEL, np.array([0.62, 0.68, 0.80]), GOLD, 0.62)
        cuffed(m, "bracer_storm")
        for k in range(4):
            x = -0.0355 + 0.0237 * k
            crack(m, [(x * 0.5, 0.196, 0.034), (x * 0.8 + 0.004, 0.210, 0.033), (x, 0.226, 0.031)], 0.0030, STORM)

    pair(m, one)


@thing("bellringer")
def bellringer(m):
    def one(m, s):
        hand(m, BRONZE, 2.6, GOLD, 0.50)
        cuffed(m, "bracer_bell")

    pair(m, one, fall=0.02)


# ---- boots


def boot(m, leather, metal=None, trim=BRONZE, tint=2.2, sole=None, high=0.30):
    """A left and a right foot are alike; the toe looks to the eye."""
    rows = []
    # The foot is skinned from heel to toe.
    for z, w, top in ((-0.078, 0.020, 0.060), (-0.070, 0.038, 0.100), (-0.040, 0.047, 0.125), (0.010, 0.046, 0.120), (0.055, 0.050, 0.088), (0.105, 0.054, 0.066), (0.145, 0.047, 0.052), (0.170, 0.030, 0.040), (0.178, 0.008, 0.026)):
        a = np.arange(28) / 28 * 2 * math.pi
        x, y = np.cos(a), np.sin(a)
        x = np.sign(x) * np.abs(x) ** 0.8 * w
        y = np.where(y > 0, np.abs(y) ** 0.85 * (top - 0.024), -np.abs(y) ** 0.4 * 0.012) + 0.024
        rows.append(np.column_stack([x, y, np.full(28, z)]))
    m.rings(rows, CLOTH, leather, cap=True, hard=0.6)
    # The sole and its heel.
    o = np.array([(0.044 * math.cos(a) * (1.12 if math.sin(a) > 0 else 0.98), 0.128 * math.sin(a) + 0.048) for a in np.linspace(0, 2 * math.pi, 30, endpoint=False)])
    loops = [np.column_stack([o[:, 0] * k, np.full(30, y), o[:, 1]]) for k, y in ((1.10, 0.0), (1.16, 0.006), (1.16, 0.016), (1.05, 0.021))]
    m.rings(loops, CLOTH if sole is None else GLOW, leather * 0.42 if sole is None else sole, cap=True, hard=0.7)
    shell(m, [(0.085, 0.044, 0.050), (0.13, 0.044, 0.050), (0.19, 0.050, 0.056), (high, 0.060, 0.066)], CLOTH, leather, square=2.1, count=36)
    shell(m, [(high - 0.002, 0.056, 0.062), (0.20, 0.046, 0.052)], CLOTH, leather * 0.15, square=2.1, count=30)
    rim(m, high, 0.0595, 0.0655, 0.0085, CLOTH if metal is None else trim, leather * 1.5 if metal is None else 1.0)
    if metal is None:
        for y in (0.112, 0.196, 0.250):
            k = np.interp(y, [0.085, 0.13, 0.19, 0.30], [0.044, 0.044, 0.050, 0.060]) + 0.003
            shell(m, [(y - 0.010, k, k + 0.006), (y + 0.010, k + 0.001, k + 0.007)], CLOTH, STRAP, square=2.1, count=36)
            start = m.mark()
            q = np.array([(-0.011, -0.012), (0.011, -0.012), (0.011, 0.012), (-0.011, 0.012)])
            follow(m, q, [(0, 0), (0, 0.004), (-0.003, 0.006), (-0.006, 0.003)], BRONZE, 1.2)
            m.move(start, turn(Y, 0.55), ((k + 0.006) * math.sin(0.55), y, (k + 0.012) * math.cos(0.55)))
        return
    # Plates over the foot.
    worn.greave(m, metal, tint, trim)
    for i, (z, w, top) in enumerate(((0.030, 0.053, 0.112), (0.066, 0.056, 0.088), (0.102, 0.058, 0.074), (0.136, 0.053, 0.062))):
        a = np.radians(np.linspace(12, 168, 16))
        path = lambda dz, k: np.column_stack([np.cos(a) * w * k, 0.020 + np.sin(a) * (top - 0.012) * k, np.full(16, z + dz)])
        front, back = path(0.030, 0.96), path(-0.012, 1.03)
        loops = np.concatenate([back[None], front[None]])
        for q in range(15):
            quad = np.array([loops[0][q], loops[0][q + 1], loops[1][q + 1], loops[1][q]])
            n = unit(np.cross(quad[1] - quad[0], quad[3] - quad[0]))
            out = quad.mean(0) - np.array([0, 0.02, z])
            face = np.array([(0, 1, 2), (0, 2, 3)])
            if np.dot(n, out) < 0:
                n, face = -n, face[:, ::-1]
            m.add(quad, np.tile(n, (4, 1)), face, metal, tint)
        m.rod(back, 0.0034, trim, 5, 1.0)


def both_feet(m, build):
    for s, at in ((-1, (-0.070, 0, -0.060)), (1, (0.058, 0, 0.020))):
        start = m.mark()
        build(m)
        m.move(start, turn(Y, 0.55 + 0.12 * s), at)


@thing("boots_1", pitch=14)
def pilgrim(m):
    both_feet(m, lambda m: boot(m, LEATHER))


@thing("boots_2", pitch=14)
def greaves(m):
    both_feet(m, lambda m: boot(m, STRAP, IRON, BRONZE, 2.2))


@thing("cinderwalkers", pitch=14)
def cinderwalkers(m):
    def one(m):
        boot(m, STRAP * 0.9, IRON, BRONZE, np.array([1.7, 1.45, 1.35]), EMBER)
        for pts in ([(0.020, 0.27, 0.078), (0.028, 0.235, 0.070), (0.016, 0.205, 0.071), (0.026, 0.170, 0.063), (0.018, 0.135, 0.062)], [(-0.030, 0.25, 0.069), (-0.022, 0.215, 0.069), (-0.034, 0.185, 0.058), (-0.024, 0.150, 0.059)]):
            crack(m, pts, 0.0044, EMBER)

    both_feet(m, one)


# ---- amulets: a chain from the upper corners and what hangs on it


def necklace(m, low, mat=GOLD, tint=1.0, cord=False, wide=0.098, high=0.135):
    pts = [(-wide * 0.80, high, -0.03), (-wide, high * 0.62, -0.01), (-wide * 0.72, high * 0.20, 0.0), (-0.012, low, 0.004)]
    for s in (1, -1):
        side = [(x * s, y, z) for x, y, z in pts]
        if cord:
            m.rod(curve(side, 14), 0.0058, CLOTH, 7, STRAP * 1.5)
        else:
            chain(m, side, 0.0125, 0.0030, mat, tint)
    if cord:
        m.rod(curve([(-wide * 0.80, high, -0.03), (0, high * 1.13, -0.05), (wide * 0.80, high, -0.03)], 14), 0.0058, CLOTH, 7, STRAP * 1.5)
    else:
        chain(m, [(-wide * 0.80, high, -0.03), (0, high * 1.13, -0.05), (wide * 0.80, high, -0.03)], 0.0125, 0.0030, mat, tint)


@thing("amulet_1", yaw=-8, big=1.02)
def pendant(m):
    necklace(m, 0.028, cord=True)
    skull(m, (0, -0.098, 0.0), 0.128, 0.0, np.array([0.95, 0.86, 0.70]))
    for s in (-1, 1):
        start = m.mark()
        m.lathe([(0.010, -0.040), (0.0125, -0.034), (0.0075, -0.015), (0.0075, 0.015), (0.0125, 0.034), (0.010, 0.040)], BONE, 9, tint=np.array([1.0, 0.92, 0.78]))
        m.move(start, turn(Z, s * 0.35), (s * 0.075, -0.030, 0.0))
        bead(m, (s * 0.052, 0.018, 0.006), 0.0105, BRONZE)
    m.lathe([(0.014, 0.016), (0.018, 0.022), (0.018, 0.032), (0.013, 0.038)], BRONZE, 14, (0, 0, 0), tint=1.1)


def reliquary(m, door, tint=1.0):
    """A little house of gold: base, two pillars, a pointed door."""
    m.block((-0.052, -0.070, -0.026), (0.052, 0.012, 0.026), mat=BRONZE, tint=1.9 * tint, bevel=0.003, rough=0, chip=0)
    for y, k in ((-0.078, 1.22), (-0.068, 1.12), (0.013, 1.14)):
        m.block((-0.052 * k, y - 0.005, -0.028 * k), (0.052 * k, y + 0.005, 0.030 * k), mat=GOLD, tint=1.0, bevel=0.002, rough=0, chip=0)
    for s in (-1, 1):
        m.lathe([(0.0085, -0.064), (0.0085, 0.008), (0.012, 0.012), (0.010, 0.020), (0.0001, 0.052)], GOLD, 12, (s * 0.052, 0, 0.022), tint=1.0, cap=False)
    o = ship(0, -0.062, -0.026, 0.058, 1.0, 9)
    follow(m, o, [(0.007, 0.026), (0.007, 0.033), (0.002, 0.036), (-0.002, 0.030)], GOLD, 1.0)
    flat(m, inset(o, -0.002), 0.028, *door)


@thing("amulet_2", yaw=-14, pitch=6)
def sealed(m):
    necklace(m, 0.106, high=0.165)
    reliquary(m, (IRON, 1.0))
    # A roof of plates, and a seal of wax over the door.
    for s in (-1, 1):
        q = np.array([(0, 0.080, 0.032), (s * 0.066, 0.016, 0.032), (s * 0.066, 0.016, -0.030), (0, 0.080, -0.030)])
        n = unit(np.array([s * 0.70, 0.72, 0]))
        m.add(q, np.tile(n, (4, 1)), np.array([(0, 1, 2), (0, 2, 3)]) if s > 0 else np.array([(0, 2, 1), (0, 3, 2)]), GOLD, 0.8)
        m.rod(np.array([(0, 0.082, 0.033), (s * 0.034, 0.049, 0.034), (s * 0.070, 0.013, 0.033)]), 0.0042, GOLD, 7)
    q = np.array([(-0.062, 0.016, 0.030), (0.062, 0.016, 0.030), (0, 0.078, 0.030)])
    m.add(q, np.tile(Z, (3, 1)), np.array([(0, 1, 2)]), BRONZE, 1.7)
    m.lathe([(0.0001, 0.112), (0.007, 0.100), (0.010, 0.090), (0.005, 0.080)], GOLD, 12, (0, 0, 0), tint=1.0, cap=False)
    a = np.arange(24) / 24 * 2 * math.pi
    wob = 1 + 0.10 * np.sin(a * 5) + 0.06 * np.sin(a * 3 + 1)
    loops = [np.column_stack([k * 0.024 * wob * np.cos(a), k * 0.024 * wob * np.sin(a) - 0.024, np.full(24, z)]) for k, z in ((1.0, 0.030), (0.96, 0.040), (0.74, 0.043), (0.68, 0.039), (0.001, 0.039))]
    m.rings(loops, WINE, 1.0, cap=False, hard=0.6)


@thing("soulreaver", yaw=-10)
def fang(m):
    necklace(m, 0.070, BRONZE, 1.6)
    t = np.linspace(0, 1, 22)
    path = np.column_stack([0.036 * np.sin(t * 2.3) - 0.014, 0.036 - 0.205 * t, 0.006 + 0.012 * np.sin(t * math.pi)])
    m.rod(path, 0.037 * (1 - t) ** 0.62 + 0.0005, BONE, 16, np.array([1.10, 1.0, 0.82]))
    m.lathe([(0.030, 0.012), (0.041, 0.016), (0.042, 0.030), (0.034, 0.046), (0.020, 0.058), (0.010, 0.068), (0.0001, 0.070)], GOLD, 22, (-0.013, 0.006, 0.006), tint=0.95, cap=False)
    for k in range(7):
        a = math.radians(-90 + 30 * k)
        spun_at = np.array([-0.013 + math.sin(a) * 0.0385, 0.020, 0.006 + math.cos(a) * 0.0385])
        m.rod(np.array([spun_at, spun_at - Y * 0.022, spun_at - Y * 0.040 - np.array([math.sin(a), 0, math.cos(a)]) * 0.004]), [0.0062, 0.0045, 0.0006], GOLD, 6)
    front = lambda i, dx: path[i] + np.array([dx, 0, (0.037 * (1 - t[i]) ** 0.62) * 0.99])
    crack(m, [front(4, -0.008), front(6, 0.002), front(8, -0.005), front(10, 0.005), front(12, -0.001), front(14, 0.004), front(16, 0.001)], 0.0040, SOUL)
    crack(m, [front(8, -0.005), front(9, -0.014), front(11, -0.012)], 0.0028, SOUL)
    crack(m, [front(10, 0.005), front(11, 0.013), front(13, 0.010)], 0.0028, SOUL)
    bezel(m, (-0.013, 0.040, 0.044), 0.0125)
    gem(m, (-0.013, 0.040, 0.046), 0.0125, SOUL)


@thing("overflow", yaw=-14, pitch=8)
def overflow(m):
    necklace(m, 0.118, high=0.185)
    reliquary(m, (GLOW, HOLY))
    # The lid hangs open over the light.
    for s in (-1, 1):
        start = m.mark()
        q = np.array([(0, 0.0, 0.030), (s * 0.090, 0.0, 0.030), (s * 0.090, 0.0, -0.030), (0, 0.0, -0.030)])
        for y, n in ((0.0025, Y), (-0.0025, -Y)):
            face = np.array([(0, 1, 2), (0, 2, 3)])
            c = np.cross(q[1] - q[0], q[2] - q[0])
            if np.dot(c, n) < 0:
                face = face[:, ::-1]
            m.add(q + Y * y, np.tile(n, (4, 1)), face, GOLD, 0.85)
        m.rod(np.array([(0, 0, 0.031), (s * 0.045, 0, 0.032), (s * 0.090, 0, 0.031)]), 0.0042, GOLD, 7)
        m.rod(np.array([(s * 0.090, 0, 0.031), (s * 0.090, 0, 0.0), (s * 0.090, 0, -0.031)]), 0.0042, GOLD, 7)
        m.move(start, turn(Z, s * 1.02), (s * 0.052, 0.018, 0))
    r = np.random.default_rng(6)
    for i in range(11):
        x = (i - 5) * 0.0085
        long = 0.125 - 0.016 * abs(i - 5) + r.uniform(-0.014, 0.014)
        way = np.array([x * 0.9, 0.0, 0.0])
        m.rod(np.array([(x, 0.012, 0.0), (x, 0.030, 0.002), np.array([x, 0.012 + long, 0.0]) + way]), [0.0040, 0.0052, 0.0003], GLOW, 6, HOLY * (1.25 if i % 2 else 0.8))
    for i in range(9):
        x = r.uniform(-0.050, 0.050)
        bead(m, (x, r.uniform(0.045, 0.125), r.uniform(0.0, 0.03)), r.uniform(0.0025, 0.0052), GLOW, HOLY)
    for x, long in ((-0.034, 0.050), (0.012, 0.030), (0.040, 0.064)):
        m.rod(np.array([(x, 0.016, 0.034), (x * 1.02, 0.016 - long * 0.5, 0.036), (x * 1.02, 0.016 - long, 0.036)]), [0.0050, 0.0036, 0.0048], GLOW, 8, HOLY)


# ---- rings


def hoop(m, r, high, thick, mat, tint, inner=None):
    """A band whose axis is y."""
    m.lathe([(r, -high * 0.42), (r + thick * 0.55, -high * 0.5), (r + thick, -high * 0.30), (r + thick * 1.1, 0), (r + thick, high * 0.30), (r + thick * 0.55, high * 0.5), (r, high * 0.42)], mat, 72, (0, 0, 0), tint=tint, cap=False)
    m.lathe([(r, high * 0.42), (r - thick * 0.10, 0), (r, -high * 0.42)], mat if inner is None else inner, 72, (0, 0, 0), tint=tint, cap=False)


def ringed(m, build, lean=0.95, spin=0.0):
    start = m.mark()
    build(m)
    m.move(start, turn(Y, spin) @ turn(X, lean))


@thing("ring_1", pitch=0, big=0.92)
def iron_band(m):
    def one(m):
        hoop(m, 0.070, 0.044, 0.013, IRON, 2.3)
        for y in (-0.0135, 0.0135):
            m.rod(worn.ring_path(0.0828, y, 72), 0.0022, BRONZE, 5, 1.2, cap=False)
        for i in range(18):
            a = i / 18 * 2 * math.pi
            d = np.array([math.sin(a), 0, math.cos(a)])
            side = np.array([math.cos(a), 0, -math.sin(a)])
            k = (i % 3 - 1) * 0.004
            m.rod(np.array([d * 0.0852 - Y * 0.008 - side * k, d * 0.0856 + side * k * 0.4, d * 0.0852 + Y * 0.008 + side * k]), 0.0018, GOLD, 5, 0.9)

    ringed(m, one, 0.92, 0.0)


def signet(m, at, r, mat, tint, lean=-0.16, build=None):
    """A round plate that grows out of the band."""
    start = m.mark()
    a = np.arange(48) / 48 * 2 * math.pi
    rows = ((0.55, -0.62), (0.80, -0.30), (1.0, -0.08), (1.03, 0.06), (0.97, 0.16), (0.88, 0.17), (0.83, 0.08), (0.001, 0.08))
    m.rings([np.column_stack([k * r * np.cos(a), k * r * np.sin(a), np.full(48, z * r)]) for k, z in rows], mat, tint, cap=False, hard=0.7)
    if build:
        inner = m.mark()
        build(m)
        m.move(inner, np.eye(3) * r, (0, 0, 0.08 * r))
    m.move(start, turn(X, lean), at)


@thing("ring_2", big=0.98)
def moonseal(m):
    cool = np.array([0.74, 0.79, 0.92])
    ringed(m, lambda m: hoop(m, 0.066, 0.032, 0.011, STEEL, cool), 0.86)

    def moon(m):
        out = np.radians(np.linspace(52, 308, 26))
        o = np.vstack([np.column_stack([0.66 * np.cos(out), 0.66 * np.sin(out)]), np.column_stack([0.22 + 0.50 * np.cos(out[::-1][1:-1]), 0.50 * np.sin(out[::-1][1:-1])])])
        follow(m, o, [(0, -0.02), (0, 0.05), (-0.035, 0.10)], GOLD, 1.0)
        flat(m, inset(o, -0.035), 0.10, GOLD, 1.0)
        bezel(m, (0.33, 0, 0.02), 0.19)
        gem(m, (0.33, 0, 0.04), 0.19, np.array([0.22, 0.50, 1.15]))

    signet(m, (0, 0.060, 0.056), 0.047, STEEL, cool, build=moon)


@thing("headsman", big=0.98)
def headsman(m):
    copper = np.array([1.0, 0.56, 0.40])

    def one(m):
        hoop(m, 0.066, 0.042, 0.013, GOLD, copper)
        for y in (-0.019, 0.019):
            m.rod(worn.ring_path(0.0755, y, 72), 0.0040, BRONZE, 6, 1.5, cap=False)

    ringed(m, one, 0.88)

    def axe(m):
        o = np.array([(-0.20, -0.20), (0.05, -0.22), (0.34, -0.52), (0.60, -0.30), (0.68, 0.0), (0.60, 0.30), (0.34, 0.52), (0.05, 0.22), (-0.20, 0.20)])
        follow(m, o, [(0, -0.02), (0, 0.06), (-0.10, 0.17)], STEEL, 0.95)
        flat(m, inset(o, -0.10), 0.17, STEEL, 0.95)
        m.rod(np.array([(-0.08, -0.72, 0.06), (-0.07, 0.0, 0.09), (-0.08, 0.62, 0.06)]), 0.085, BRONZE, 9, 1.8)
        bezel(m, (-0.08, 0.0, 0.17), 0.13)
        gem(m, (-0.08, 0.0, 0.19), 0.13, BLOOD)

    signet(m, (0, 0.060, 0.056), 0.050, GOLD, copper * 0.8, build=axe)


@thing("echoes", big=1.0)
def echoes(m):
    """Three bands, each a little later than the last."""
    for k, (mat, tint, spin) in enumerate(((STEEL, np.array([0.78, 0.74, 0.92]), -0.62), (GOLD, 1.0, 0.0), (STEEL, np.array([0.62, 0.58, 0.84]), 0.62))):
        start = m.mark()
        hoop(m, 0.070, 0.022, 0.0085, mat, tint)
        m.rod(worn.ring_path(0.0792, 0, 72), 0.0016, GLOW, 6, ECHO, cap=False)
        m.move(start, turn(Z, spin * 0.75) @ turn(X, 0.92), (0.0, 0.0, 0.0))
    bezel(m, (0, 0.064, 0.060), 0.019)
    gem(m, (0, 0.064, 0.063), 0.019, ECHO, sides=6)


# ---- pictures


def fitted(name):
    build, yaw, pitch, roll, above, wide, big, shift = THINGS[name]
    m = Mesh(name)
    build(m)
    high = np.concatenate([part[0][:, 1] for part in m.parts])
    way = turn(X, math.radians(pitch)) @ turn(Y, math.radians(yaw)) @ np.diag([wide, 1.0, 1.0])
    way = turn(Z, math.radians(roll)) @ way
    p = np.concatenate([part[0] for part in m.parts]) @ way.T
    counted = p[high > above] if above is not None else p
    lo, hi = counted.min(0), counted.max(0)
    size = (SIDE - 2 * RIM) / max(hi[0] - lo[0], hi[1] - lo[1]) * big
    mid = (lo + hi) / 2
    m.move(0, way * size, -mid * size + np.array([SIDE / 2 + shift[0], SIDE / 2 + shift[1], 0]))
    return m


def main():
    args = sys.argv[sys.argv.index("--") + 1 :]
    out = Path(args[0])
    out.mkdir(parents=True, exist_ok=True)
    rest = args[1:]
    samples = int(rest.pop(0)) if rest and rest[0].isdigit() else 96
    for name in rest or THINGS:
        shoot(out / f"{name}.png", fitted(name), SIDE, SIDE, 2, samples, things=True)


main()
