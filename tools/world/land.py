"""Tools to lay out a place: ground, paths, buildings, things that lie around.

A `Land` is a sheet of ground samples half a metre apart. Heights and surfaces are
painted with masks made from distances; pieces of the kit are put on top. `save`
writes the `.map` file the game reads and a plan for the eye.

Axes are those of the game: x to the right, z towards the viewer; north is -z.
Angles in degrees, counter-clockwise seen from above.
"""

import math
import re
import struct
from pathlib import Path

import cv2
import numpy as np
from scipy import ndimage

STEP = 0.5
ROOT = Path(__file__).resolve().parents[2]

ASH, DIRT, MUD, MOSS, STRAW, FLAGS, CRAZED, COBBLES, RUBBLE = range(9)
SHOWN = np.array([(58, 54, 52), (96, 82, 70), (62, 56, 50), (62, 78, 46), (104, 94, 62), (112, 112, 118), (104, 100, 108), (92, 94, 98), (120, 112, 104)], float)


def smooth(x):
    x = np.clip(x, 0, 1)
    return x * x * (3 - 2 * x)


class Kit:
    """Names, sizes and ground plans from kit.ron."""

    def __init__(self, path=ROOT / "assets/models/kit.ron"):
        text = path.read_text()
        self.pieces = {}
        row = re.compile(r'"([\w]+)": \(mesh: (\d+), height: ([\d.]+), reach: ([\d.]+), fire: (None|Some\(\([^)]*\)\)), gives: [\w.()]+, wide: [\d.]+, plan: (None|Some\(\(x: (-?\d+), z: (-?\d+), w: (\d+), h: (\d+),\s*low: "([^"]*)",\s*tall: "([^"]*)")')
        for m in row.finditer(text):
            plan = None
            if m[6] != "None":
                grid = lambda s: np.array([[c == "#" for c in line] for line in s.split("/")])
                plan = (int(m[7]) * 0.125, int(m[8]) * 0.125, grid(m[11]), grid(m[12]))
            self.pieces[m[1]] = {"height": float(m[3]), "reach": float(m[4]), "fire": m[5] != "None", "plan": plan}
        self.family = {}
        for name in self.pieces:
            self.family.setdefault(re.sub(r"_\d+$", "", name), []).append(name)

    def pick(self, name, rng):
        if name in self.pieces:
            return name
        return self.family[name][rng.integers(len(self.family[name]))]


class Land:
    def __init__(self, name, x0, z0, x1, z1, seed=1):
        self.name, self.x0, self.z0 = name, x0, z0
        self.w, self.d = int((x1 - x0) / STEP) + 1, int((z1 - z0) / STEP) + 1
        self.X, self.Z = np.meshgrid(x0 + np.arange(self.w) * STEP, z0 + np.arange(self.d) * STEP)
        self.h = np.zeros_like(self.X)
        self.kinds = np.zeros((9, *self.X.shape))
        self.kinds[ASH] = 1
        self.water, self.soot = np.zeros_like(self.X), np.zeros_like(self.X)
        self.hold = np.ones_like(self.X)
        self.rng = np.random.default_rng(seed)
        self.kit = Kit()
        self.props, self.anchors, self.zones, self.packs, self.pools = [], {}, [], [], []
        self.busy = []  # circles that scattered things keep clear of
        self.drop = -6.0

    # ---- distances (negative inside) and masks

    def disc(self, x, z, r):
        return np.hypot(self.X - x, self.Z - z) - r

    def rect(self, x, z, w, d, turn=0.0, round_=0.0):
        c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        dx, dz = self.X - x, self.Z - z
        u, v = np.abs(c * dx - s * dz) - w / 2 + round_, np.abs(s * dx + c * dz) - d / 2 + round_
        return np.hypot(np.maximum(u, 0), np.maximum(v, 0)) + np.minimum(np.maximum(u, v), 0) - round_

    def line(self, points, width=0.0):
        best = np.full_like(self.X, 1e9)
        for (ax, az), (bx, bz) in zip(points[:-1], points[1:]):
            dx, dz = bx - ax, bz - az
            t = np.clip(((self.X - ax) * dx + (self.Z - az) * dz) / (dx * dx + dz * dz + 1e-9), 0, 1)
            best = np.minimum(best, np.hypot(self.X - ax - t * dx, self.Z - az - t * dz))
        return best - width / 2

    def poly(self, points):
        inside = np.zeros_like(self.X, bool)
        n = len(points)
        for i in range(n):
            (ax, az), (bx, bz) = points[i], points[(i + 1) % n]
            cross = (az > self.Z) != (bz > self.Z)
            with np.errstate(divide="ignore", invalid="ignore"):
                at = (bx - ax) * (self.Z - az) / (bz - az) + ax
            inside ^= cross & (self.X < at)
        edge = self.line([*points, points[0]])
        return np.where(inside, -edge, edge)

    def mask(self, distance, feather=1.0, rough=0.0, grain=3.0):
        """1 inside, 0 outside; `rough` metres of ragged edge."""
        if rough:
            distance = distance + self.noise(grain) * rough
        return smooth(0.5 - distance / max(feather, 1e-3))

    def noise(self, size, octaves=4, seed=None):
        """Soft noise in about -1..1 with patches of `size` metres."""
        rng = self.rng if seed is None else np.random.default_rng(seed)
        out, weight, total = np.zeros_like(self.X), 1.0, 0.0
        for _ in range(octaves):
            cells = max(size / STEP, 1.5)
            grid = rng.normal(0, 1, (int(self.d / cells) + 4, int(self.w / cells) + 4))
            at = np.mgrid[0 : self.d, 0 : self.w] / cells + rng.random((2, 1, 1))
            out += weight * ndimage.map_coordinates(grid, at, order=3, mode="wrap")
            total += weight
            weight, size = weight * 0.5, size * 0.5
        return np.clip(out / total / 1.1, -1.5, 1.5)

    # ---- ground

    def raise_(self, mask, amount):
        self.h += mask * amount

    def level(self, mask, height):
        self.h = self.h * (1 - mask) + height * mask

    def ramp(self, x, z, w, d, low, high, turn=0.0, feather=0.4):
        """A slope that climbs from its front (+z side) to its back."""
        c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        v = s * (self.X - x) + c * (self.Z - z)
        t = np.clip(0.5 - v / d, 0, 1)
        m = self.mask(self.rect(x, z, w, d, turn), feather)
        self.h = self.h * (1 - m) + (low + (high - low) * t) * m

    def cover(self, kind, mask):
        self.kinds *= 1 - mask
        self.kinds[kind] += mask

    def wet(self, mask, amount=1.0):
        self.water = np.maximum(self.water, mask * amount)

    def burn(self, mask, amount=1.0):
        self.soot = np.maximum(self.soot, mask * amount)

    def road(self, points, width, kind=COBBLES, border=DIRT, sink=0.10, worn=0.5):
        """A path: paved middle, trodden borders, sunk a little into the ground."""
        d = self.line(points)
        self.cover(border, self.mask(d - width / 2 - 0.9, 1.6, 0.8))
        self.h -= smooth(1.4 - d / (width / 2)) * sink
        flat = ndimage.gaussian_filter(self.h, 5)
        m = self.mask(d - width / 2 - 0.4, 2.0)
        self.h = self.h * (1 - m) + flat * m
        self.cover(kind, self.mask(d - width / 2, 0.7, 0.45) * (1 - worn * smooth(self.noise(4.0) * 0.8 + 0.35)))
        return d

    # ---- pieces

    def height(self, x, z):
        i = np.clip((x - self.x0) / STEP, 0, self.w - 1.001)
        j = np.clip((z - self.z0) / STEP, 0, self.d - 1.001)
        a, b = int(i), int(j)
        u, v = i - a, j - b
        h = self.h
        return (h[b, a] * (1 - u) + h[b, a + 1] * u) * (1 - v) + (h[b + 1, a] * (1 - u) + h[b + 1, a + 1] * u) * v

    def put(self, piece, x, z, turn=0.0, size=1.0, y=0.0, keep=None):
        name = self.kit.pick(piece, self.rng)
        self.props.append((name, x, z, turn % 360, size, y))
        info = self.kit.pieces[name]
        if keep is None and info["plan"]:
            keep = info["reach"] * size * 0.8
        if keep:
            self.busy.append((x, z, keep))
        return name

    def wall(self, ax, az, bx, bz, pattern="wall", ends=None, bay=4.0, y=0.0):
        """Bays from a to b; `pattern` is one piece or a list that repeats. The front looks left of the way a -> b... seen from above."""
        length = math.hypot(bx - ax, bz - az)
        n = max(1, round(length / bay))
        turn = math.degrees(math.atan2(-(bz - az), bx - ax))
        pattern = [pattern] if isinstance(pattern, str) else pattern
        for i in range(n):
            t = (i + 0.5) / n
            name = pattern[i % len(pattern)]
            if name:
                self.put(name, ax + (bx - ax) * t, az + (bz - az) * t, turn, length / n / bay, y)
        if ends:
            for x, z in ((ax, az), (bx, bz)):
                self.put(ends, x, z, turn, 1.0, y)

    def row(self, piece, ax, az, bx, bz, count, turn=0.0, size=1.0, jitter=0.0, y=0.0):
        for i in range(count):
            t = i / max(count - 1, 1)
            r = self.rng
            self.put(piece if isinstance(piece, str) else piece[i % len(piece)], ax + (bx - ax) * t + r.normal(0, 1) * jitter * 0.3, az + (bz - az) * t + r.normal(0, 1) * jitter * 0.3, turn + r.normal(0, 1) * jitter * 12, size, y)

    def strew(self, pieces, where, spacing, sizes=(0.85, 1.2), clear=0.0, count=None, upright=True):
        """Scatter pieces where a random number falls below the mask, never closer than `spacing`, never on something that stands."""
        r = self.rng
        cell = spacing / math.sqrt(2)
        taken, out = {}, 0
        area = self.w * self.d * STEP * STEP
        for _ in range(int(area / (spacing * spacing) * 5)):
            x, z = self.x0 + r.random() * (self.w - 1) * STEP, self.z0 + r.random() * (self.d - 1) * STEP
            i, j = int((x - self.x0) / STEP), int((z - self.z0) / STEP)
            if r.random() > where[j, i]:
                continue
            key = (int(x / cell), int(z / cell))
            near = [taken.get((key[0] + a, key[1] + b)) for a in range(-2, 3) for b in range(-2, 3)]
            if any(q and math.hypot(q[0] - x, q[1] - z) < spacing for q in near):
                continue
            if any(math.hypot(q[0] - x, q[1] - z) < q[2] + clear for q in self.busy):
                continue
            taken[key] = (x, z)
            name = pieces if isinstance(pieces, str) else pieces[r.integers(len(pieces))]
            self.put(name, x, z, r.uniform(0, 360), r.uniform(*sizes), keep=0)
            out += 1
            if count and out >= count:
                break
        return out

    def feet(self):
        """Metres from every sample of the ground to what stands on it. Stairs count: they carry feet, but nothing lies on them."""
        free = self.cells() == 0
        gx, gz = np.meshgrid(self.x0 + (np.arange(free.shape[1]) + 0.5) * 0.25, self.z0 + (np.arange(free.shape[0]) + 0.5) * 0.25)
        for name, x, z, turn, size, _ in self.props:
            if name == "steps":
                c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
                u, v = c * (gx - x) - s * (gz - z), s * (gx - x) + c * (gz - z)
                free &= (np.abs(u) > 2.0 * size) | (np.abs(v + 0.2) > 1.7 * size)
        far = ndimage.distance_transform_edt(free) * 0.25
        j = np.clip(((self.Z - self.z0) / 0.25).astype(int), 0, far.shape[0] - 1)
        i = np.clip(((self.X - self.x0) / 0.25).astype(int), 0, far.shape[1] - 1)
        return far[j, i]

    def cut_off(self, hand=3.6):
        """Names on the plan that nobody gets to on foot from `spawn`, by the rules of the game. What is only looked at is called `sight_…`."""
        cells = self.cells()
        shape = tuple(2 * (n // 2) for n in cells.shape)
        h = self.h
        corners = h[:-1, :-1], h[:-1, 1:], h[1:, :-1], h[1:, 1:]
        a, b, c, d = corners
        slope = np.hypot((b - a + d - c) / 2, (c - a + d - b) / 2) / STEP
        shut = (slope > 1.15) | (sum(corners) / 4 < self.drop)
        shut = np.kron(shut, np.ones((2, 2), bool))[: shape[0], : shape[1]] | (cells[: shape[0], : shape[1]] > 0)
        parts, _ = ndimage.label(ndimage.distance_transform_edt(~shut) * 0.25 > 0.45)
        spot = lambda x, z: (int((z - self.z0) / 0.25), int((x - self.x0) / 0.25))
        home = parts[spot(*self.anchors["spawn"][:2])]
        assert home, f"{self.name}: nobody can stand at spawn"
        far = ndimage.distance_transform_edt(parts != home) * 0.25
        named = {**self.anchors, **{pack[0]: pack[1:3] for pack in self.packs}}
        return [name for name, (x, z, *_) in named.items() if far[spot(x, z)] > hand and not name.startswith("sight_")]

    def anchor(self, name, x, z, turn=0.0):
        self.anchors[name] = (x, z, turn)

    def zone(self, name, x, z, w, d):
        self.zones.append((name, x - w / 2, z - d / 2, x + w / 2, z + d / 2))

    def pack(self, name, x, z, kinds, spread=2.5):
        self.packs.append((name, x, z, kinds, spread))

    def pool(self, x, z, w, d, level):
        self.pools.append((x, z, w, d, level))

    # ---- files

    def cells(self):
        """Blocked cells in the plan, a quarter metre each: 1 low, 2 tall."""
        grid = np.zeros((int((self.d - 1) * STEP / 0.25), int((self.w - 1) * STEP / 0.25)), np.uint8)
        for name, x, z, turn, size, _ in self.props:
            plan = self.kit.pieces[name]["plan"]
            if plan is None:
                continue
            px, pz, low, tall = plan
            reach = self.kit.pieces[name]["reach"] * size + 0.3
            i0, i1 = int((x - reach - self.x0) / 0.25), int((x + reach - self.x0) / 0.25) + 1
            j0, j1 = int((z - reach - self.z0) / 0.25), int((z + reach - self.z0) / 0.25) + 1
            i0, j0, i1, j1 = max(i0, 0), max(j0, 0), min(i1, grid.shape[1]), min(j1, grid.shape[0])
            if i0 >= i1 or j0 >= j1:
                continue
            gx, gz = np.meshgrid(self.x0 + (np.arange(i0, i1) + 0.5) * 0.25 - x, self.z0 + (np.arange(j0, j1) + 0.5) * 0.25 - z)
            c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
            u, v = (c * gx - s * gz) / size, (s * gx + c * gz) / size
            a, b = np.floor((u - px) / 0.125).astype(int), np.floor((v - pz) / 0.125).astype(int)
            ok = (a >= 0) & (b >= 0) & (a < low.shape[1]) & (b < low.shape[0])
            a, b = np.where(ok, a, 0), np.where(ok, b, 0)
            grid[j0:j1, i0:i1] |= (ok & low[b, a]).astype(np.uint8) | ((ok & tall[b, a]).astype(np.uint8) << 1)
        return grid

    def save(self, folder, plan=None):
        folder = Path(folder)
        folder.mkdir(parents=True, exist_ok=True)
        kinds = np.clip(self.kinds, 0, None)
        kinds = kinds / np.maximum(kinds.sum(0), 1e-6)
        low, high = float(self.h.min()), float(self.h.max())
        scale = max(high - low, 0.01) / 65535
        heights = np.round((self.h - low) / scale).astype("<u2")
        paint = np.dstack([*(np.round(k * 255) for k in kinds), np.round(np.clip(self.water, 0, 1) * 255), np.round(np.clip(self.soot, 0, 1) * 255), np.round(np.clip(self.hold, 0, 1) * 255)]).astype("u1")
        num = lambda v: f"{v:.3f}".rstrip("0").rstrip(".") + (".0" if float(v) == int(v) else "") if abs(v - round(v)) > 5e-4 else f"{round(v)}.0"
        rows = [f"(name: \"{self.name}\", x: {num(self.x0)}, z: {num(self.z0)}, w: {self.w}, d: {self.d}, low: {low!r}, scale: {scale!r}, drop: {num(self.drop)},"]
        rows.append("props: [" + ",\n".join(f'("{n}", {num(x)}, {num(z)}, {num(t)}, {num(s)}, {num(y)})' for n, x, z, t, s, y in self.props) + "],")
        rows.append("anchors: {" + ", ".join(f'"{k}": ({num(x)}, {num(z)}, {num(t)})' for k, (x, z, t) in self.anchors.items()) + "},")
        rows.append("zones: [" + ", ".join(f'("{n}", {num(a)}, {num(b)}, {num(c)}, {num(d)})' for n, a, b, c, d in self.zones) + "],")
        rows.append("packs: [" + ", ".join(f'("{n}", {num(x)}, {num(z)}, [{", ".join(chr(34) + k + chr(34) for k in kinds)}], {num(s)})' for n, x, z, kinds, s in self.packs) + "],")
        rows.append("pools: [" + ", ".join(f"({num(x)}, {num(z)}, {num(w)}, {num(d)}, {num(l)})" for x, z, w, d, l in self.pools) + "])")
        head = "\n".join(rows).encode()
        head += b" " * (-len(head) % 4)
        path = folder / f"{self.name}.map"
        path.write_bytes(b"LAND" + struct.pack("<I", len(head)) + head + heights.tobytes() + paint.tobytes())
        print(f"{path}: {self.w} x {self.d} samples, {len(self.props)} pieces, height {low:.1f} to {high:.1f} m, {path.stat().st_size // 1024} KB")
        for name in self.cut_off():
            print(f"{self.name}: nobody gets to {name}")
        if plan:
            self.draw(plan)

    def draw(self, path, scale=6):
        kinds = self.kinds / np.maximum(self.kinds.sum(0), 1e-6)
        rgb = np.tensordot(kinds, SHOWN, (0, 0))
        gz, gx = np.gradient(self.h, STEP)
        light = (0.75 - gx * 0.55 + gz * 0.35) / np.sqrt(1 + gx**2 + gz**2)
        rgb = rgb * np.clip(light, 0.25, 1.4)[..., None] * (1 - 0.6 * self.soot[..., None])
        rgb = rgb * (1 - 0.5 * self.water[..., None]) + np.array([40, 60, 90]) * 0.5 * self.water[..., None]
        rgb[self.h < self.drop] = (12, 14, 24)
        size = (int((self.w - 1) * STEP * scale), int((self.d - 1) * STEP * scale))
        img = cv2.resize(np.clip(rgb * 1.25, 0, 255).astype(np.uint8), size, interpolation=cv2.INTER_LINEAR)
        cells = cv2.resize(self.cells(), size, interpolation=cv2.INTER_NEAREST)
        img[cells == 1] = (0.45 * img[cells == 1] + 0.55 * np.array([190, 160, 110])).astype(np.uint8)
        img[cells >= 2] = (235, 225, 205)
        img = img[:, :, ::-1].copy()
        at = lambda x, z: (int((x - self.x0) * scale), int((z - self.z0) * scale))
        for name, x, z, *_ in self.props:
            if self.kit.pieces[name]["fire"]:
                cv2.circle(img, at(x, z), 5, (30, 140, 255), -1)
        for n, x0, z0, x1, z1 in self.zones:
            cv2.rectangle(img, at(x0, z0), at(x1, z1), (120, 200, 120), 1)
            cv2.putText(img, n, (at(x0, z0)[0] + 4, at(x0, z0)[1] + 14), cv2.FONT_HERSHEY_SIMPLEX, 0.42, (120, 220, 120), 1, cv2.LINE_AA)
        for n, x, z, kinds_, spread in self.packs:
            cv2.circle(img, at(x, z), int(spread * scale), (70, 70, 230), 1)
            cv2.putText(img, f"{n} {len(kinds_)}", (at(x, z)[0] - 20, at(x, z)[1] + 4), cv2.FONT_HERSHEY_SIMPLEX, 0.36, (90, 90, 255), 1, cv2.LINE_AA)
        for n, (x, z, _) in self.anchors.items():
            cv2.drawMarker(img, at(x, z), (255, 220, 80), cv2.MARKER_CROSS, 12, 2)
            cv2.putText(img, n, (at(x, z)[0] + 8, at(x, z)[1] - 4), cv2.FONT_HERSHEY_SIMPLEX, 0.42, (255, 230, 120), 1, cv2.LINE_AA)
        for k in range(int(self.x0 // 20 * 20), int(self.x0 + (self.w - 1) * STEP) + 1, 20):
            cv2.putText(img, str(k), (at(k, 0)[0], 10), cv2.FONT_HERSHEY_SIMPLEX, 0.35, (255, 255, 255), 1)
        for k in range(int(self.z0 // 20 * 20), int(self.z0 + (self.d - 1) * STEP) + 1, 20):
            cv2.putText(img, str(k), (2, at(0, k)[1]), cv2.FONT_HERSHEY_SIMPLEX, 0.35, (255, 255, 255), 1)
        cv2.imwrite(str(path), img, [cv2.IMWRITE_JPEG_QUALITY, 85])
