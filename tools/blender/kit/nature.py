"""What grows and lies around: burnt trees, trunks, rocks, dead grass, bones."""

import math
from pathlib import Path

import numpy as np

from pieces import piece
from shapes import BARK, BONE, CLIFF, STRAW, UP, turn, unit

# Read at once: the builders run in parallel and must not share an open archive.
with np.load(Path(__file__).parent / "scans.npz") as archive:
    SCANS = dict(archive)


def scan(m, name, mat, size=None, spin=None, sink=0.0, at=(0, 0, 0), tint=None, squash=1.0):
    """A scanned form, scaled so that its longest side is `size`."""
    p, f = SCANS[name + "_p"].astype(float), SCANS[name + "_f"].astype(int)
    if size:
        p = p * (size / np.ptp(p, axis=0).max())
    p[:, 1] *= squash
    if spin is not None:
        p = p @ np.asarray(spin).T
        p[:, 1] -= p[:, 1].min()
    n = np.zeros_like(p)
    face = np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]])
    for k in range(3):
        np.add.at(n, f[:, k], face)
    p = p + np.asarray(at, float) - UP * sink
    m.add(p, n, f, mat, m.tone(0.06) if tint is None else tint)


@piece("rock", variants=6)
def rock(m):
    """Boulders from knee to head height, a third of them in the ground."""
    k = int(m.name[-1]) - 1
    name, size, sink = [("rock_c", 2.6, 0.45), ("rock_b", 2.9, 0.35), ("boulder", 1.9, 0.2), ("rock_a", 2.3, 0.15), ("rock_d", 1.3, 0.1), ("rock_e", 1.5, 0.15)][k]
    scan(m, name, CLIFF, size, turn(UP, k * 1.3), sink)


@piece("stones", variants=3)
def stones(m):
    """A group of small rocks."""
    r = m.rng
    for i in range(7):
        a, q = r.uniform(0, 6.3), 1.1 * math.sqrt(r.random())
        name = ["rock_d", "rock_e", "rock_f", "boulder"][r.integers(4)]
        scan(m, name, CLIFF, r.uniform(0.25, 0.75) * (1.4 if i == 0 else 0.8), turn(UP, r.uniform(0, 6.3)), 0.05, (q * math.cos(a), 0, q * math.sin(a)))


@piece("crag", variants=4)
def crag(m):
    """Outcrops of piled boulders, 7 to 11 m long and taller than a man: they close a place."""
    k = int(m.name[-1]) - 1
    forms = ["rock_c", "rock_b", "boulder", "rock_a", "rock_d"]
    # form, longest side, turn, x, y, z, squash
    piles = [
        [(0, 4.8, 0.7, -1.9, 0, 0, 1), (1, 4.6, 2.0, 1.7, 0, 0.2, 1), (2, 2.7, 0.4, 0.3, 0, 1.9, 1), (3, 3.0, 1.1, 0.1, 1.9, -0.3, 1.1), (4, 1.8, 0.2, -3.6, 0, 1.4, 1)],
        [(1, 5.4, 0.3, -2.9, 0, 0, 1), (0, 4.4, 2.4, 0.6, 0, -0.5, 1.15), (1, 4.8, 3.5, 3.6, 0, 0.3, 0.9), (3, 3.4, 0.2, -0.8, 1.7, 0.2, 1.1), (2, 2.4, 2.2, 2.1, 0, 1.9, 1), (4, 2.0, 1.2, -1.6, 0, 2.2, 1)],
        [(0, 5.2, 1.9, 0, 0, 0, 1.25), (2, 3.6, 0.9, -2.6, 0, 0.9, 1), (3, 3.4, 2.6, 2.5, 0, 0.6, 1.2), (4, 2.2, 0.4, 1.0, 0, 2.3, 1), (2, 2.2, 3.0, 0.4, 3.0, -0.3, 1)],
        [(0, 4.6, 0.7, -1.4, 0, 0, 1), (1, 4.2, 2.0, 1.7, 0, 0.3, 1), (2, 2.6, 0.4, 0.4, 0, 1.7, 1)],
    ][k]
    for form, size, spin, x, y, z, squash in piles:
        scan(m, forms[form], CLIFF, size, turn(UP, spin), 0.0 if y else size * 0.13, (x, y, z), squash=squash)


@piece("log", variants=2, foot=0.10)
def log(m):
    k = int(m.name[-1])
    scan(m, "log" if k == 1 else "log_b", BARK, 3.6 if k == 1 else 4.3, None, 0.05, tint=0.8)


@piece("stump", variants=2)
def stump(m):
    k = int(m.name[-1])
    scan(m, "stump" if k == 1 else "stump_b", BARK, 1.35, None, 0.03, tint=0.75)


def root(m, at, a, length, radius, tint, forks):
    """One root that creeps over the ground, dips into it and splits."""
    r = m.rng
    count = 7
    points, size = [np.asarray(at, float)], [radius]
    for i in range(1, count + 1):
        t = i / count
        a += r.normal(0, 0.24)
        step = length / count
        ground = 0.035 * math.sin(i * 1.7 + a) - 0.02 - (0.12 if i == count else 0)
        high = points[0][1] * max(1 - 2.6 * t, 0) ** 1.6 + ground * min(3 * t, 1)
        points.append(np.array([points[-1][0] + step * math.cos(a), high, points[-1][2] + step * math.sin(a)]))
        size.append(radius * (1 - t) ** 0.75 + 0.012)
        if forks and i in (3, 4) and r.random() < 0.8:
            root(m, points[-1] + UP * 0.01, a + r.choice([-1, 1]) * r.uniform(0.5, 0.9), length * r.uniform(0.35, 0.55), size[-1] * 0.8, tint, 0)
    m.rod(points, size, BARK, 7 if forks else 5, tint, cap=False)


@piece("roots", variants=2)
def roots(m):
    """What a felled tree leaves: a torn foot whose roots still hold on to the ground."""
    r = m.rng
    k = int(m.name[-1])
    tint = np.array([0.72, 0.66, 0.62])
    m.rod([(0, -0.1, 0), (0.02, 0.20, 0.01), (0.05, 0.44, 0.03)], [0.44, 0.31, 0.26], BARK, 11, tint)
    for i in range(12):
        # Splinters of the break.
        a = i * 0.524 + r.uniform(-0.2, 0.2)
        foot = np.array([0.19 * math.cos(a) + 0.05, 0.36, 0.19 * math.sin(a) + 0.03])
        lean = np.array([math.cos(a), 0, math.sin(a)]) * r.uniform(-0.04, 0.06)
        m.rod([foot, foot + UP * r.uniform(0.12, 0.42) + lean], [0.06, 0.008], BARK, 5, tint * 1.3, cap=False)
    for i in range(6):
        a = i * 1.047 + r.uniform(-0.25, 0.25)
        root(m, (0.16 * math.cos(a), 0.24, 0.16 * math.sin(a)), a, r.uniform(1.0, 2.0 if k == 1 else 1.5), r.uniform(0.13, 0.19), tint, 1)


def branch(m, at, way, radius, length, depth, bend, tint):
    r = m.rng
    count = 6 if depth == 0 else 5 if depth == 1 else 4
    points, radii = [np.array(at, float)], [radius]
    d = unit(way)
    for i in range(count):
        d = unit(d + r.normal(0, bend, 3) + UP * (0.10 if depth < 2 else 0.02))
        points.append(points[-1] + d * length / count)
        radii.append(radius * (1 - (i + 1) / count * (0.80 if depth == 0 else 0.7 if depth == 1 else 0.85)))
    if depth == 0:
        foot = [points[0] - UP * 0.25, points[0] + UP * 0.05]
        points = foot + [points[0] + (points[1] - points[0]) * 0.35] + points[1:]
        radii = [radius * 1.75, radius * 1.45, radius * 1.05] + radii[1:]
    m.rod(points, radii, BARK, max(4, 10 - 2 * depth), tint, cap=False)
    if depth >= 3:
        return
    grow = [5, 4, 3][depth]
    for i in range(grow):
        t = (0.45 + 0.55 * (i + r.uniform(0, 0.8)) / grow) if depth == 0 else r.uniform(0.3, 1.0)
        k = min(int(t * (len(points) - 1)), len(points) - 2)
        part = t * (len(points) - 1) - k
        start = points[k] * (1 - part) + points[k + 1] * part
        along = unit(points[k + 1] - points[k])
        away = unit(np.cross(along, r.normal(size=3)))
        lean = r.uniform(0.6, 1.15)
        q = radii[k] * (1 - part) + radii[k + 1] * part
        branch(m, start, along * math.cos(lean) + away * math.sin(lean), q * r.uniform(0.5, 0.7), length * r.uniform(0.42, 0.68), depth + 1, bend * 1.15, tint)


@piece("tree", variants=5, wide=0.45)
def tree(m):
    """Burnt trees, 5 to 7 m, black and leafless; the last one is broken off."""
    k = int(m.name[-1])
    r = m.rng
    tint = np.array([0.62, 0.58, 0.56])
    if k == 5:
        branch(m, (0, 0, 0), (0.12, 1, 0.05), 0.26, 2.2, 2, 0.10, tint)
    else:
        lean = r.normal(0, 0.16, 2)
        branch(m, (0, 0, 0), (lean[0], 1, lean[1]), [0.24, 0.30, 0.20, 0.27][k - 1], [3.4, 3.9, 3.0, 3.3][k - 1], 0, 0.16, tint)
    for i in range(5):
        a = i * 1.257 + r.uniform(-0.3, 0.3)
        d = np.array([math.cos(a), 0, math.sin(a)])
        reach = r.uniform(0.7, 1.3)
        m.rod([d * 0.12 + UP * 0.30, d * 0.34 + UP * 0.12, d * reach * 0.7 + UP * 0.02, d * reach - UP * 0.12], [0.13, 0.10, 0.06, 0.02], BARK, 6, tint, cap=False)


@piece("bush", variants=3, soft=True)
def bush(m):
    """Burnt thorn bush."""
    r = m.rng
    tint = np.array([0.80, 0.70, 0.62])
    for i in range(9):
        a = i * 0.7 + r.uniform(-0.2, 0.2)
        d = unit(np.array([math.cos(a) * 0.8, r.uniform(0.6, 1.3), math.sin(a) * 0.8]))
        p, q = [np.zeros(3)], [0.028]
        for j in range(4):
            d = unit(d + r.normal(0, 0.25, 3) + UP * 0.04)
            p.append(p[-1] + d * r.uniform(0.16, 0.26))
            q.append(0.028 * (1 - (j + 1) / 4.6))
        m.rod(p, q, BARK, 4, tint, cap=False)
        for j in (1, 2, 3):
            e = unit(np.cross(d, r.normal(size=3)) + d * 0.6)
            m.rod([p[j], p[j] + e * 0.13, p[j] + unit(e + r.normal(0, 0.3, 3)) * 0.27], [0.014, 0.010, 0.002], BARK, 3, tint, cap=False)


def blades(m, count, spread, high, reach, width, tint):
    """Dry grass: bent blades that lean away from the middle."""
    r = m.rng
    p, n, f, tints = [], [], [], []
    for i in range(count):
        a, q = r.uniform(0, 6.3), spread * math.sqrt(r.random())
        foot = np.array([q * math.cos(a), -0.03, q * math.sin(a)])
        out = unit(foot * [1, 0, 1] + r.normal(0, 0.12, 3) * [1, 0, 1])
        side = np.array([-out[2], 0, out[0]])
        h, far, w = r.uniform(*high), r.uniform(*reach), r.uniform(*width)
        mid = foot + UP * h * 0.62 + out * far * 0.35
        tip = foot + UP * h * r.uniform(0.75, 1.0) + out * far
        b = len(p)
        p += [foot - side * w, foot + side * w, mid - side * w * 0.8, mid + side * w * 0.8, tip]
        n += [unit(UP + out * 0.25)] * 5
        shade = r.uniform(0.75, 1.25) * np.asarray(tint, float)
        tints += [shade * 0.45] * 2 + [shade * 0.95] * 2 + [shade * 1.35]
        f += [(b, b + 1, b + 3), (b, b + 3, b + 2), (b + 2, b + 3, b + 4)]
    p, n, f = np.array(p), np.array(n), np.array(f)
    m.add(p, n, np.vstack([f, f[:, ::-1]]), STRAW, np.array(tints), uv=p[:, [0, 1]] * 1.0)


@piece("grass", variants=4, soft=True)
def grass(m):
    """A tuft of dead grass."""
    k = int(m.name[-1])
    blades(m, [30, 38, 46, 34][k - 1], [0.26, 0.34, 0.42, 0.24][k - 1], [(0.22, 0.52), (0.16, 0.40), (0.20, 0.46), (0.34, 0.66)][k - 1], (0.08, 0.30), (0.010, 0.018), (1.0, 1.0, 1.0))


@piece("sedge", variants=3, soft=True)
def sedge(m):
    """High grass where nobody walks: at the foot of walls, between graves, by the water."""
    k = int(m.name[-1])
    blades(m, 58, [0.46, 0.58, 0.40][k - 1], (0.42, 0.95), (0.14, 0.46), (0.012, 0.020), (1.15, 1.05, 0.85))
    r = m.rng
    for i in range(7):
        a, q = r.uniform(0, 6.3), 0.3 * math.sqrt(r.random())
        foot = np.array([q * math.cos(a), 0, q * math.sin(a)])
        lean = np.array([math.cos(a), 0, math.sin(a)]) * r.uniform(0.05, 0.25)
        h = r.uniform(0.8, 1.15)
        m.rod([foot, foot + UP * h * 0.6 + lean * 0.4, foot + UP * h + lean], [0.005, 0.004, 0.003], STRAW, 3, 0.9, cap=False)
        m.rod([foot + UP * h + lean, foot + UP * (h + 0.06) + lean * 1.1, foot + UP * (h + 0.15) + lean * 1.3], [0.006, 0.013, 0.003], STRAW, 4, (1.2, 0.95, 0.7), cap=False)


def bone(m, a, b, radius, tint):
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = b - a
    m.rod([a, a + d * 0.08, a + d * 0.2, a + d * 0.8, a + d * 0.92, b], np.array([1.2, 1.7, 0.85, 0.8, 1.6, 1.2]) * radius, BONE, 6, tint)


def skull(m, at, size, spin, tint):
    start = m.mark()
    m.lathe([(0.02, -0.02), (0.40, 0.05), (0.52, 0.30), (0.50, 0.55), (0.34, 0.78), (0.05, 0.86)], BONE, 12, tint=tint)
    m.block((-0.27, -0.20, 0.10), (0.27, 0.16, 0.52), mat=BONE, tint=tint, bevel=0.07, rough=0.01, chip=0)
    dark = np.array([0.05, 0.04, 0.04])
    for x in (-0.19, 0.19):
        m.stone((x, 0.34, 0.45), (0.22, 0.20, 0.12), BONE, tint=dark, facets=9)
    m.stone((0, 0.14, 0.52), (0.10, 0.14, 0.07), BONE, tint=dark, facets=8)
    m.move(start, turn(UP, spin) @ turn((1, 0, 0), m.rng.uniform(-0.5, 0.3)) * size, at)


@piece("bones", variants=3, soft=True)
def bones(m):
    """A scatter of old bones and a skull or two."""
    r = m.rng
    for i in range(14):
        a, q = r.uniform(0, 6.3), 0.8 * math.sqrt(r.random())
        c = np.array([q * math.cos(a), 0.03 + r.uniform(0, 0.05), q * math.sin(a)])
        b = r.uniform(0, 6.3)
        d = np.array([math.cos(b), r.uniform(-0.1, 0.25), math.sin(b)]) * r.uniform(0.13, 0.26)
        bone(m, c - d, c + d, 0.018, m.tone(0.12) * 0.85)
    for i in range(int(m.name[-1])):
        a = r.uniform(0, 6.3)
        skull(m, (0.45 * math.cos(a), 0.03, 0.45 * math.sin(a)), 0.22, r.uniform(0, 6.3), m.tone(0.08) * 0.9)


@piece("bone_heap", variants=2)
def bone_heap(m):
    """An ossuary heap, waist high."""
    r = m.rng
    for i in range(70):
        a, q = r.uniform(0, 6.3), math.sqrt(r.random())
        y = 0.72 * max(0.0, 1 - q**1.4) * r.uniform(0.55, 1.0) + 0.04
        c = np.array([q * 1.15 * math.cos(a), y, q * 0.95 * math.sin(a)])
        b = r.uniform(0, 6.3)
        d = np.array([math.cos(b), r.uniform(-0.35, 0.35), math.sin(b)]) * r.uniform(0.16, 0.30)
        bone(m, c - d, c + d, 0.021, m.tone(0.14) * 0.85)
    for i in range(17):
        a, q = r.uniform(0, 6.3), math.sqrt(r.random()) * 0.92
        y = 0.72 * max(0.0, 1 - q**1.4)
        skull(m, (q * 1.1 * math.cos(a), y, q * 0.9 * math.sin(a)), 0.24, r.uniform(0, 6.3), m.tone(0.10) * 0.95)
