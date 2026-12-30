#!/usr/bin/env python3
"""Draws a chapter as an old map in ink, from the plan the world itself is made of.

    python3 tools/ui/chart.py <chapter plan> <out dir>        e.g. reliquary out/chart

Writes chart_<name>.webp and a line for assets/data/ui_charts.ron. The picture is turned like
the camera: up is north-east. Its channels are not colours; the shader gives them ink and paper:

    red    walls and edges, drawn firmly
    green  hatching, trees, stones, tufts: the fine pen
    blue   half: open ground; more: paved; less: the deep
"""

import importlib
import math
import sys
from pathlib import Path

import cv2
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "world"))
from land import COBBLES, CRAZED, FLAGS, STEP, smooth  # noqa: E402

HEADING = (0.6402, -0.7682)  # `HEADING` of src/world/view.rs
RIGHT, DOWN = np.array((0.7682, 0.6402)), np.array((-0.6402, 0.7682))
DOTS = 6  # pixels of a metre in the finished picture
FINE = 2  # how many times larger it is drawn
# Grown things and rubble get signs of the pen instead of their ground plan.
GROWN = ("tree", "bush", "grass", "sedge", "rock", "crag", "stones", "scatter", "roots", "bones", "stump", "log", "slabs", "rubble", "candle_floor", "bedroll", "sacks", "stores", "goods", "pot", "campfire")


def family(name):
    return name.rstrip("0123456789").rstrip("_")


class Pen:
    def __init__(self, land, margin):
        self.land = land
        corner = np.array([(x, z) for x in (land.x0 + margin, land.x0 + (land.w - 1) * STEP - margin) for z in (land.z0 + margin, land.z0 + (land.d - 1) * STEP - margin)])
        u, v = corner @ RIGHT, corner @ DOWN
        # The corners of the plan are wilderness: they are cut off.
        cut = 21.0
        self.u0, self.v0 = u.min() + cut, v.min() + cut
        self.wide, self.high = u.max() - cut - self.u0, v.max() - cut - self.v0
        self.k = DOTS * FINE
        self.w, self.h = int(self.wide * self.k), int(self.high * self.k)
        self.ink = np.zeros((self.h, self.w), np.float32)
        self.fine = np.zeros((self.h, self.w), np.float32)
        gu, gv = np.meshgrid(self.u0 + (np.arange(self.w) + 0.5) / self.k, self.v0 + (np.arange(self.h) + 0.5) / self.k)
        rng = np.random.default_rng(5)
        self.rng = rng
        # No line of a hand is straight.
        wander = lambda s, a: cv2.resize(rng.normal(0, a, (int(self.high / s) + 2, int(self.wide / s) + 2)).astype(np.float32), (self.w, self.h), interpolation=cv2.INTER_CUBIC)
        gu = gu + wander(5.0, 0.16) + wander(1.4, 0.05)
        gv = gv + wander(5.0, 0.16) + wander(1.4, 0.05)
        self.x, self.z = gu * RIGHT[0] + gv * DOWN[0], gu * RIGHT[1] + gv * DOWN[1]

    def sheet(self, grid, step=STEP, mode=cv2.INTER_CUBIC, empty=0.0):
        """A grid of the plan as it lies under the drawing."""
        ax = ((self.x - self.land.x0) / step - (0.5 if step != STEP else 0.0)).astype(np.float32)
        az = ((self.z - self.land.z0) / step - (0.5 if step != STEP else 0.0)).astype(np.float32)
        return cv2.remap(grid.astype(np.float32), ax, az, mode, borderMode=cv2.BORDER_CONSTANT, borderValue=empty)

    def at(self, x, z):
        p = np.array((x, z))
        return ((p @ RIGHT - self.u0) * self.k, (p @ DOWN - self.v0) * self.k)

    def stroke(self, sheet, points, width, dark=1.0):
        """A line of the pen: a little thicker in the middle than at its ends."""
        points = np.asarray(points, float)
        for i in range(len(points) - 1):
            t = (i + 0.5) / max(len(points) - 1, 1)
            thick = max(int(round(width * self.k / 6 * (0.6 + 0.8 * math.sin(math.pi * t)))), 1)
            a, b = (tuple(int(round(c * 16)) for c in p) for p in points[i : i + 2])
            layer = float(dark)
            cv2.line(sheet, a, b, layer, thick, cv2.LINE_AA, 4)

    def edge(self, mask, width):
        """The outline of a mask, `width` metres thick."""
        inside = cv2.distanceTransform((mask > 0.5).astype(np.uint8), cv2.DIST_L2, 5)
        outside = cv2.distanceTransform((mask <= 0.5).astype(np.uint8), cv2.DIST_L2, 5)
        far = np.where(mask > 0.5, inside, outside) / self.k
        return smooth(1.0 - (far - width * 0.5) * self.k / 2.0)


def draw(land):
    pen = Pen(land, 2.0)
    rng = pen.rng
    k = pen.k
    height = pen.sheet(land.h, empty=0.0)
    inside = pen.sheet(np.ones_like(land.h), mode=cv2.INTER_LINEAR)

    # What was built: its own plan, grown together where stones touch.
    everything = land.props
    land.props = [p for p in everything if family(p[0]) not in GROWN]
    cells = land.cells()
    land.props = everything
    soft = lambda m: cv2.GaussianBlur(m.astype(np.float32), (0, 0), 0.9)
    tall = pen.sheet(soft(cells >= 2), 0.25)
    low = pen.sheet(soft(cells == 1), 0.25)
    walls = smooth((tall - 0.30) / 0.30)
    pen.ink = np.maximum(pen.ink, walls)
    rim = pen.edge(low > 0.40, 0.20)
    pen.fine = np.maximum(pen.fine, np.maximum(rim * 0.9, (low > 0.40) * 0.30))
    # The shadow side of every wall gets a second, thinner line.
    shift = np.float32([[1, 0, 0.55 * k], [0, 1, 0.75 * k]])
    shade = cv2.warpAffine(walls.astype(np.float32), shift, (pen.w, pen.h))
    pen.fine = np.maximum(pen.fine, np.clip(shade - walls, 0, 1) * 0.42)

    # The deep: a firm edge with teeth that point down into it.
    deep = pen.sheet((land.h < land.drop).astype(np.float32), mode=cv2.INTER_LINEAR)
    deep = cv2.GaussianBlur(deep, (0, 0), 0.35 * k)
    brink = pen.sheet((land.h < land.drop * 0.42).astype(np.float32), mode=cv2.INTER_LINEAR)
    brink = cv2.GaussianBlur(brink, (0, 0), 0.4 * k)
    pen.ink = np.maximum(pen.ink, pen.edge(brink, 0.34) * inside)

    # Slopes: strokes that run down them, close where it is steep.
    level = cv2.GaussianBlur(height, (0, 0), 0.8 * k)
    gy, gx = np.gradient(level, 1.0 / k)
    steep = np.hypot(gx, gy)
    built = cv2.dilate((np.maximum(tall, low) > 0.3).astype(np.uint8), np.ones((int(k * 0.7), int(k * 0.7)), np.uint8))
    paved = np.clip(pen.sheet(land.kinds[COBBLES] + land.kinds[FLAGS] + land.kinds[CRAZED]), 0, 1)
    paved = cv2.GaussianBlur(paved.astype(np.float32), (0, 0), 0.5 * k)
    gap = 1.15
    for j in np.arange(0, pen.high, gap):
        for i in np.arange(0, pen.wide, gap):
            u, v = (i + rng.uniform(0, gap)) * k, (j + rng.uniform(0, gap)) * k
            a, b = int(u), int(v)
            if not (0 <= a < pen.w and 0 <= b < pen.h):
                continue
            s = steep[b, a]
            if s < 0.42 or built[b, a] or rng.random() > (s - 0.30) * 1.6 or inside[b, a] < 0.5:
                continue
            way = -np.array((gx[b, a], gy[b, a])) / s
            long_ = min(0.8 + s * 1.1, 2.6) * rng.uniform(0.7, 1.15) * k
            bend = np.array((-way[1], way[0])) * rng.uniform(-0.12, 0.12) * long_
            points = [np.array((u, v)) + way * long_ * t + bend * math.sin(math.pi * t) for t in np.linspace(-0.4, 0.6, 5)]
            pen.stroke(pen.fine, points, 0.9, min(0.45 + s * 0.35, 1.0))

    # Edges of the ways: a broken thin line, laid as slabs were laid.
    line = pen.edge(paved > 0.42, 0.13)
    broken = cv2.resize(rng.random((int(pen.high / 1.7), int(pen.wide / 1.7))).astype(np.float32), (pen.w, pen.h), interpolation=cv2.INTER_LINEAR)
    pen.fine = np.maximum(pen.fine, line * smooth((broken - 0.30) / 0.2) * 0.75 * (built == 0))

    # Signs of the pen.
    taken = np.zeros((int(pen.high) + 1, int(pen.wide) + 1), bool)
    for name, x, z, turn, size, _ in sorted(everything, key=lambda p: pen.at(p[1], p[2])[1]):
        kind = family(name)
        u, v = pen.at(x, z)
        if not (4 < u < pen.w - 4 and 4 < v < pen.h - 4):
            continue
        cell = (int(v / k), int(u / k))
        put = lambda sheet, points, width, dark=1.0: pen.stroke(sheet, np.asarray(points, float) * k * size + (u, v), width, dark)
        j = lambda a=0.12: rng.uniform(-a, a)
        clear = lambda wide, high: cv2.ellipse(pen.fine, (int(u), int(v - high * 0.5 * k)), (int(wide * k), int(high * 0.62 * k)), 0, 0, 360, 0.0, -1, cv2.LINE_AA)
        if kind == "tree":
            # Burnt trees: a stem, and branches that nobody trims.
            clear(0.9, 3.4)
            lean = j(0.25)
            top = (lean, -3.3 + j(0.4))
            put(pen.fine, [(0, 0.1), (lean * 0.3, -1.4), top], 1.7)
            for side in (-1, 1, -1, 1):
                t = rng.uniform(0.38, 0.86)
                foot = (lean * t * 0.8, -3.3 * t)
                reach = (1.0 - t) * 1.5 + 0.45
                put(pen.fine, [foot, (foot[0] + side * reach * 0.6, foot[1] - reach * 0.42), (foot[0] + side * reach, foot[1] - reach * 0.95 + j())], 1.1)
            put(pen.fine, [(-0.5, 0.15), (0.1, 0.22), (0.75, 0.1)], 0.8, 0.7)
        elif kind == "crag":
            # Rock that stands: a peak with its shadow to the right.
            tall_ = 3.6 + j(0.6)
            wide = 2.6 + j(0.4)
            cv2.fillPoly(pen.fine, [np.int32(np.array([(-wide, 0.5), (-0.3, -tall_), (wide, 0.5)]) * k * size + (u, v))], 0.0, cv2.LINE_AA)
            put(pen.ink, [(-wide, 0.5), (-wide * 0.55, -tall_ * 0.45), (-0.3, -tall_), (wide * 0.35, -tall_ * 0.55 + j()), (wide * 0.6, -tall_ * 0.3), (wide, 0.5)], 1.3, 0.85)
            for t in np.linspace(0.12, 0.85, 6):
                a = (-0.3 + (wide + 0.3) * t, -tall_ + (tall_ + 0.5) * t)
                put(pen.fine, [a, (a[0] - 0.55 - 0.5 * t, a[1] + 0.9 + 0.5 * t)], 0.9, 0.85)
        elif kind == "rock" and size > 0.75:
            clear(0.7, 0.8)
            put(pen.fine, [(-0.75, 0.2), (-0.5, -0.45), (0.1, -0.65 + j()), (0.6, -0.25), (0.8, 0.2)], 1.1, 0.9)
            put(pen.fine, [(0.25, -0.2), (0.1, 0.2)], 0.8, 0.7)
        elif kind == "grave":
            clear(0.55, 1.2)
            put(pen.ink, [(0, 0.15), (0, -1.45)], 1.4, 0.9)
            put(pen.ink, [(-0.5, -0.95), (0.5, -0.95)], 1.3, 0.9)
        elif kind == "tent":
            size *= 1.25
            clear(1.6, 1.9)
            put(pen.ink, [(-1.5, 0.4), (0, -1.9), (1.5, 0.4), (-1.5, 0.4)], 1.4, 0.95)
            put(pen.fine, [(0, -1.8), (-0.35, 0.35)], 0.9)
            put(pen.fine, [(0, -1.8), (0.45, 0.35)], 0.9)
        elif kind == "steps":
            pass
        elif kind in ("grass", "sedge", "bush") and not taken[cell] and rng.random() < (0.10 if kind == "bush" else 0.045):
            taken[max(cell[0] - 4, 0) : cell[0] + 5, max(cell[1] - 5, 0) : cell[1] + 6] = True
            if built[min(int(v), pen.h - 1), min(int(u), pen.w - 1)]:
                continue
            for way in (-0.55, 0.0, 0.5):
                put(pen.fine, [(way * 0.5, 0.0), (way + j(0.08), -0.75 - 0.3 * (way == 0))], 0.9, 0.75)

    # Stairs: treads across the way.
    for name, x, z, turn, size, _ in everything:
        if family(name) != "steps":
            continue
        c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        reach = land.kit.pieces[name]["reach"] * size
        for t in np.arange(-reach * 0.7, reach * 0.7, 0.75):
            ends = [(x + c * a + s * t, z - s * a + c * t) for a in (-reach * 0.6, reach * 0.6)]
            pen.stroke(pen.fine, [pen.at(*p) for p in ends], 1.2)

    tone = 0.5 + 0.5 * smooth((paved - 0.25) / 0.35) * (1 - deep)
    tone = tone * (1 - smooth((brink - 0.4) / 0.4) * 0.45) * (1 - smooth(deep * 1.2) * 0.9)
    tone = tone * inside + 0.5 * (1 - inside)
    small = (pen.w // FINE, pen.h // FINE)
    channels = [cv2.resize(np.clip(c, 0, 1).astype(np.float32), small, interpolation=cv2.INTER_AREA) for c in (tone, pen.fine * inside, pen.ink * inside)]
    # Sixteen steps are enough for ink, and half the bytes.
    picture = np.dstack([np.round(c * 15) * 17 for c in channels]).astype(np.uint8)
    return pen, picture


if __name__ == "__main__":
    plan, out = sys.argv[1], Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    land = importlib.import_module(plan).L
    pen, picture = draw(land)
    cv2.imwrite(str(out / f"chart_{land.name}.webp"), picture, [cv2.IMWRITE_WEBP_QUALITY, 101])
    line = f'    "{land.name}": ({pen.u0:.2f}, {pen.v0:.2f}, {picture.shape[1] / DOTS:.2f}, {picture.shape[0] / DOTS:.2f}),\n'
    (out / "ui_charts.ron").write_text("// Left upper corner and size of every drawn map, in metres, turned like the camera.\n// Written by tools/ui/chart.py.\n{\n" + line + "}\n")
    # For the eye: ink on paper.
    ink, fine, tone = (picture[:, :, c].astype(float) / 255 for c in (2, 1, 0))
    paper = np.dstack([np.full_like(ink, c) for c in (120, 160, 188)]) * (0.85 + 0.3 * (tone - 0.5))[..., None]
    paper *= np.where(tone < 0.5, 0.45 + 1.1 * tone, 1.0)[..., None]
    dark = np.clip(np.maximum(ink, fine * 0.75), 0, 1)[..., None]
    look = paper * (1 - dark) + np.array((22, 30, 44)) * dark
    cv2.imwrite(str(out / f"{land.name}.jpg"), look, [cv2.IMWRITE_JPEG_QUALITY, 90])
    print(line.strip(), picture.shape, (out / f"chart_{land.name}.webp").stat().st_size // 1024, "KB")
