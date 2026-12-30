"""Mesh building for the kit: bevelled stones, mouldings, turned and extruded shapes.

Axes are those of the game: x along a piece, y up, z towards its front. Metres.
A vertex carries position, normal, a texture position in metres, a tint and a
surface: its layer in the texture arrays and a seed that shifts the texture, so
that no two stones show the same patch. A negative seed means "use the texture
position as it is" (timber, iron, cloth: anything with a direction).
"""

import math

import numpy as np

# Surfaces, in the order of `KIND` in assets/shaders/kit.wgsl.
ASHLAR, MASONRY, CLIFF, PLANKS, BARK, SLATES, IRON, BRONZE, COALS, WAX, CLOTH, BONE, GOLD, MARBLE, STRAW, STEEL, GLOW, SHADE = range(18)
# Added to the kind of a surface that closes a piece where its upper part is taken away.
LID = 0.25

UP = np.array([0.0, 1.0, 0.0])


def unit(v):
    v = np.asarray(v, float)
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


def turn(axis, angle):
    """Rotation matrix around an axis (Rodrigues)."""
    x, y, z = unit(axis)
    c, s = math.cos(angle), math.sin(angle)
    k = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
    return np.eye(3) + s * k + (1 - c) * (k @ k)


def _box_tables():
    corners = np.array([[x, y, z] for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)], float)
    index = {tuple(c): i for i, c in enumerate(corners.astype(int))}
    where, verts = [], {}
    for axis in range(3):
        u, v = (axis + 1) % 3, (axis + 2) % 3
        for side in (-1, 1):
            for su, sv in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                c = [0, 0, 0]
                c[axis], c[u], c[v] = side, su, sv
                nu, nv = list(c), list(c)
                nu[u], nv[v] = -su, -sv
                verts[(axis, side, su, sv)] = len(where)
                where.append((index[tuple(c)], index[tuple(nu)], index[tuple(nv)], axis, side, u, su, v, sv))
    b = 0.2
    p = np.array([corners[w[0]] + b * (corners[w[1]] - corners[w[0]]) / 2 + b * (corners[w[2]] - corners[w[0]]) / 2 for w in where])
    faces = []

    def put(ids):
        for tri in ((ids[0], ids[1], ids[2]), (ids[0], ids[2], ids[3])) if len(ids) == 4 else (ids,):
            a, q, r = p[list(tri)]
            faces.append(tri if np.dot(np.cross(q - a, r - a), a + q + r) > 0 else (tri[0], tri[2], tri[1]))

    for axis in range(3):
        u, v = (axis + 1) % 3, (axis + 2) % 3
        for side in (-1, 1):
            put([verts[(axis, side, su, sv)] for su, sv in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
    key = lambda c, axis: next(i for i, w in enumerate(where) if w[0] == index[tuple(c)] and w[3] == axis)
    for axis in range(3):  # edges run along `axis`
        u, v = (axis + 1) % 3, (axis + 2) % 3
        for su in (-1, 1):
            for sv in (-1, 1):
                a, d = [0, 0, 0], [0, 0, 0]
                a[axis], a[u], a[v] = -1, su, sv
                d[axis], d[u], d[v] = 1, su, sv
                put([key(a, u), key(d, u), key(d, v), key(a, v)])
    for c in corners.astype(int):
        put([key(c, 0), key(c, 1), key(c, 2)])
    return corners, where, np.array(faces)


CORNERS, _WHERE, BOX_FACES = _box_tables()
_W = np.array([w[:3] for w in _WHERE])
_AXIS = np.array([[1.0 if i == w[3] else 0.0 for i in range(3)] for w in _WHERE]) * np.array([w[4] for w in _WHERE])[:, None]


class Mesh:
    """Grows by shapes; `arrays()` gives the finished vertex data."""

    def __init__(self, name, seed=0):
        self.name = name
        self.rng = np.random.default_rng([seed, *name.encode()])
        self.parts = []
        self.count = 0

    def add(self, p, n, f, mat, tint=1.0, seed=None, uv=None):
        p, n = np.asarray(p, float), unit(n)
        n[~n.any(1)] = UP
        count = len(p)
        tint = np.broadcast_to(np.asarray(tint, float), (count, 3)) if np.ndim(tint) else np.full((count, 3), float(tint))
        seed = self.rng.random() if seed is None else seed
        if uv is None:
            uv = np.zeros((count, 2))
        else:
            seed = -1.0
        self.parts.append([p, n, np.asarray(uv, float), tint, np.tile([[float(mat), seed]], (count, 1)), np.asarray(f, int) + self.count])
        self.count += count
        return self

    def arrays(self):
        return [np.concatenate(a) for a in zip(*self.parts)]

    def move(self, start, matrix=None, offset=(0, 0, 0)):
        """Turn and shift everything added since part number `start`."""
        for part in self.parts[start:]:
            if matrix is not None:
                part[0] = part[0] @ np.asarray(matrix).T
                part[1] = unit(part[1] @ np.linalg.inv(matrix))
            part[0] = part[0] + np.asarray(offset, float)
        return self

    def mark(self):
        return len(self.parts)

    # ---- stones

    def tone(self, spread=0.13):
        """Every stone its own shade, now and then a dark or a warm one."""
        r = self.rng
        value = 1.0 + r.normal(0, spread)
        if r.random() < 0.08:
            value *= r.uniform(0.68, 0.85)
        warm = r.normal(0, 0.018)
        return np.clip(value * np.array([1 + warm, 1.0, 1 - warm]), 0.45, 1.5)

    def hexa(self, corners, mat=ASHLAR, bevel=0.028, rough=0.010, chip=0.10, tint=None, seed=None, pillow=0.10):
        """A cut stone from its eight corners, ordered as `CORNERS`."""
        r = self.rng
        c = np.array(corners, float)
        centre = c.mean(0)
        size = min(np.linalg.norm(c[4] - c[0]), np.linalg.norm(c[2] - c[0]), np.linalg.norm(c[1] - c[0]))
        rough = min(rough, size * 0.06)
        c += np.clip(r.normal(0, rough, (8, 3)), -2 * rough, 2 * rough)
        for i in np.nonzero(r.random(8) < chip)[0]:
            c[i] += unit(centre - c[i]) * r.uniform(0.03, 0.10) * min(1.0, size / 0.35)
        bevel = min(bevel * r.uniform(0.75, 1.35), size * 0.22)
        a, u, v = c[_W[:, 0]], c[_W[:, 1]], c[_W[:, 2]]
        p = a + unit(u - a) * bevel + unit(v - a) * bevel
        n = np.empty_like(p)
        for k in range(0, 24, 4):
            q = p[k : k + 4]
            flat = unit(np.cross(q[2] - q[0], q[3] - q[1]))
            if np.dot(flat, q.mean(0) - centre) < 0:
                flat = -flat
            n[k : k + 4] = flat + pillow * unit(q - q.mean(0))
        faces = BOX_FACES
        if np.linalg.det(np.array([c[4] - c[0], c[2] - c[0], c[1] - c[0]])) < 0:
            faces = faces[:, ::-1]
        return self.add(p, n, faces, mat, self.tone() if tint is None else tint, seed)

    def block(self, lo, hi, tilt=0.0, **k):
        lo, hi = np.asarray(lo, float), np.asarray(hi, float)
        c = (lo + hi) / 2 + CORNERS * (hi - lo) / 2
        if tilt:
            mid = (lo + hi) / 2
            c = (c - mid) @ turn(self.rng.normal(size=3), self.rng.normal(0, tilt)).T + mid
        return self.hexa(c, **k)

    def stone(self, centre, size, mat=ASHLAR, tint=None, facets=None):
        """A broken lump: the hull of a few points, hard edges."""
        r = self.rng
        n = facets or r.integers(9, 14)
        q = unit(r.normal(size=(n, 3))) * r.uniform(0.75, 1.0, (n, 1)) * np.asarray(size, float) / 2
        tris = hull(q)
        spin = turn(r.normal(size=3), r.uniform(0, 6.3))
        q = q @ spin.T * 1.0
        q[:, 1] *= np.asarray(size, float).min() / max(np.ptp(q[:, 1]), 1e-6) if np.ndim(size) else 1.0
        p = q[tris].reshape(-1, 3)
        flat = unit(np.cross(p[1::3] - p[0::3], p[2::3] - p[0::3])).repeat(3, 0)
        soft = unit(p)
        return self.add(p + np.asarray(centre, float), flat * 0.75 + soft * 0.35, np.arange(len(p)).reshape(-1, 3), mat, self.tone() if tint is None else tint)

    def heap(self, spread, height, count, sizes=(0.12, 0.5), mat=ASHLAR, blocks=0.4, centre=(0, 0, 0)):
        """Rubble: big pieces low and in the middle, small ones around."""
        r = self.rng
        sx, sz = spread
        for i in range(count):
            t = (i / max(count - 1, 1)) ** 0.8
            size = sizes[1] * (1 - t) + sizes[0] * t
            size *= r.uniform(0.75, 1.25)
            radius = np.sqrt(r.random()) * (0.35 + 0.65 * t)
            angle = r.uniform(0, 2 * math.pi)
            x, z = radius * math.cos(angle), radius * math.sin(angle)
            top = height * max(0.0, 1 - radius**1.3)
            y = r.uniform(0.25, 1.0) * top + size * 0.12
            at = np.array([x * sx / 2, y, z * sz / 2]) + np.asarray(centre, float)
            if r.random() < blocks and size > 0.18:
                h = np.array([size * r.uniform(0.9, 1.7), size * r.uniform(0.6, 0.9), size * r.uniform(0.7, 1.0)]) / 2
                c = CORNERS * h @ turn(r.normal(size=3), r.uniform(0, 1.0)).T @ turn(UP, r.uniform(0, 6.3)).T + at
                self.hexa(c, mat=mat, chip=0.35, rough=0.02)
            else:
                self.stone(at, np.array([size * r.uniform(0.9, 1.3), size * r.uniform(0.6, 0.9), size]), mat=mat)
        return self

    # ---- mouldings and turned work

    def sweep(self, path, profile, normal, mat=ASHLAR, tint=1.0, closed=False, cap=True, joints=0, uv=False, smooth=False):
        """Draw a profile (u across, v along `normal`) along a path. `joints` cuts it into stones of about that length."""
        path, profile = np.asarray(path, float), np.asarray(profile, float)
        normal = np.broadcast_to(np.asarray(normal, float), path.shape)
        if closed:
            tangent = np.roll(path, -1, 0) - np.roll(path, 1, 0)
        else:
            tangent = np.gradient(path, axis=0)
        tangent = unit(tangent)
        side = unit(np.cross(normal, tangent))
        lift = unit(np.cross(tangent, side))
        m, along = len(profile), np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
        ring = path[:, None] + side[:, None] * profile[None, :, :1] + lift[:, None] * profile[None, :, 1:]
        edge = np.roll(profile, -1, 0) - profile
        out = unit(np.stack([edge[:, 1], -edge[:, 0]], 1))
        area = 0.5 * np.sum(profile[:, 0] * np.roll(profile[:, 1], -1) - np.roll(profile[:, 0], -1) * profile[:, 1])
        if area < 0:
            out = -out
        round_ = np.concatenate([[0], np.cumsum(np.linalg.norm(edge, axis=1))])
        cuts = [0, len(path) - 1]
        if joints:
            marks = np.searchsorted(along, np.arange(joints, along[-1] - joints * 0.4, joints))
            cuts = sorted({0, *marks.tolist(), len(path) - 1})
        spans = list(zip(cuts[:-1], cuts[1:]))
        for lo, hi in spans:
            ids = np.arange(lo, hi + 1)
            seed, tone = self.rng.random(), np.asarray(tint) * (self.tone(0.09) if joints else 1.0)
            for j in range(m):
                k = (j + 1) % m
                if smooth:
                    na, nb = unit(out[j] + out[j - 1]), unit(out[j] + out[k])
                else:
                    na = nb = out[j]
                strip = np.stack([ring[ids, j], ring[ids, k]], 1).reshape(-1, 3)
                nrm = np.stack([side[ids] * na[0] + lift[ids] * na[1], side[ids] * nb[0] + lift[ids] * nb[1]], 1).reshape(-1, 3)
                q = len(ids)
                f = []
                for i in range(q - 1):
                    a, b, c, d = 2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2
                    f += [(a, b, c), (a, c, d)]
                f = np.array(f)
                test = np.cross(strip[f[0, 1]] - strip[f[0, 0]], strip[f[0, 2]] - strip[f[0, 0]])
                if np.dot(test, nrm[0] + nrm[1]) < 0:
                    f = f[:, ::-1]
                t = np.stack([np.stack([along[ids], np.full(q, round_[j])], 1), np.stack([along[ids], np.full(q, round_[j + 1])], 1)], 1).reshape(-1, 2) if uv else None
                self.add(strip, nrm, f, mat, tone, seed, t)
            if cap and not closed:
                for i, sign in ((lo, -1), (hi, 1)):
                    if joints or i in (0, len(path) - 1):
                        self.fan(ring[i], tangent[i] * sign, mat, tone, seed)
        return self

    def fan(self, loop, normal, mat, tint=1.0, seed=None):
        """Close a loop with a flat cap (star-shaped outlines only)."""
        loop = np.asarray(loop, float)
        m = len(loop)
        p = np.vstack([loop, loop.mean(0)])
        f = np.array([(i, (i + 1) % m, m) for i in range(m)])
        if np.dot(np.cross(p[1] - p[0], p[m] - p[0]), normal) < 0:
            f = f[:, ::-1]
        return self.add(p, np.tile(normal, (m + 1, 1)), f, mat, tint, seed)

    def rings(self, loops, mat=ASHLAR, tint=None, cap=True, joints=(), wrap=None, hard=0.75):
        """Skin a stack of closed loops (same count each, seen from above counter-clockwise).
        Loops listed in `joints` start a new stone. `wrap` gives metres per turn for a directed texture."""
        loops = np.asarray(loops, float)
        k, m = loops.shape[:2]
        dv = np.empty_like(loops)
        du = np.roll(loops, -1, 1) - np.roll(loops, 1, 1)
        flat = np.empty((k - 1, m, 3))
        for i in range(k - 1):
            e = np.roll(loops[i], -1, 0) - loops[i] + np.roll(loops[i + 1], -1, 0) - loops[i + 1]
            flat[i] = np.cross(e, loops[i + 1] + np.roll(loops[i + 1], -1, 0) - loops[i] - np.roll(loops[i], -1, 0))
            weak = np.linalg.norm(flat[i], axis=1) < 1e-10
            flat[i][weak] = UP * 1e-6
        flat = unit(flat)
        tone = self.tone() if tint is None else tint
        seed = self.rng.random()
        height = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(loops.mean(1), axis=0), axis=1) + 1e-6)])
        for i in range(k - 1):
            if i in joints:
                seed = self.rng.random()
                tone = self.tone(0.08) if tint is None else tint
            quads = flat[i]
            above = flat[i + 1] if i + 2 < k else quads
            below = flat[i - 1] if i > 0 else quads
            low = np.where((quads * below).sum(1, keepdims=True) > hard, quads + below, quads)
            top = np.where((quads * above).sum(1, keepdims=True) > hard, quads + above, quads)
            soft = lambda q: np.where((q * np.roll(q, 1, 0)).sum(1, keepdims=True) > hard, q + np.roll(q, 1, 0), q)
            hard_l = lambda q: np.where((q * np.roll(q, -1, 0)).sum(1, keepdims=True) > hard, q + np.roll(q, -1, 0), q)
            low, top = unit(low), unit(top)
            nxt = (np.arange(m) + 1) % m
            p = np.concatenate([loops[i], loops[i][nxt], loops[i + 1][nxt], loops[i + 1]])
            n = np.concatenate([soft(low), hard_l(low), hard_l(top), soft(top)])
            a = np.arange(m)
            f = np.concatenate([np.stack([a, a + 3 * m, a + 2 * m], 1), np.stack([a, a + 2 * m, a + m], 1)])
            q = p[f[0]]
            if np.dot(np.cross(q[1] - q[0], q[2] - q[0]), n[f[0]].sum(0)) < 0:
                f = f[:, ::-1]
            uv = None
            if wrap:
                turns = np.arange(m) / m * wrap
                uv = np.concatenate([np.stack([np.full(m, h), t], 1) for h, t in ((height[i], turns), (height[i], turns + wrap / m), (height[i + 1], turns + wrap / m), (height[i + 1], turns))])
            self.add(p, n, f, mat, tone, seed, uv)
        if cap:
            self.fan(loops[-1], UP, mat, tone, seed)
        return self

    def lathe(self, profile, mat=ASHLAR, sides=24, centre=(0, 0, 0), wrap=None, tint=None, cap=True, wobble=0.0):
        """Turn a list of (radius, height) around y."""
        a = -np.arange(sides) / sides * 2 * math.pi
        ring = np.stack([np.cos(a), np.zeros(sides), np.sin(a)], 1)
        loops = [ring * max(r, 1e-4) * (1 + self.rng.normal(0, wobble, (sides, 1)) if wobble else 1) + UP * h + np.asarray(centre, float) for r, h in profile]
        return self.rings(loops, mat, tint, cap, wrap=wrap)

    def extrude(self, outline, depth, mat=ASHLAR, bevel=0.03, tint=None, y=(0, 1, 0), hard=0.6):
        """A slab with the given outline in x, y (counter-clockwise), bevelled front and back, centred on z = 0."""
        o = np.asarray(outline, float)
        e = np.roll(o, -1, 0) - o
        out = unit(np.stack([e[:, 1], -e[:, 0]], 1))
        inner = o - bevel * unit(out + np.roll(out, 1, 0)) * 1.15
        d = depth / 2
        lift = lambda q, z: np.column_stack([q, np.full(len(q), z)])
        loops = np.array([lift(inner, -d), lift(o, -d + bevel), lift(o, d - bevel), lift(inner, d)])
        tone = self.tone() if tint is None else tint
        seed = self.rng.random()
        self.rings(loops, mat, tone, cap=False, hard=hard)
        for part in self.parts[-3:]:
            part[4][:, 1] = seed
        self.fan(lift(inner, d), (0, 0, 1), mat, tone, seed)
        return self.fan(lift(inner, -d), (0, 0, -1), mat, tone, seed)

    # ---- timber and iron

    def beam(self, a, b, width, height, mat=PLANKS, bevel=0.015, tint=None, roll=0.0, warp=0.0):
        """A squared timber or bar from a to b, texture along its length."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        along = b - a
        length = np.linalg.norm(along)
        axis = along / length
        ref = UP if abs(axis[1]) < 0.95 else np.array([1.0, 0, 0])
        side = unit(np.cross(axis, ref))
        lift = np.cross(side, axis)
        if roll:
            side, lift = math.cos(roll) * side + math.sin(roll) * lift, math.cos(roll) * lift - math.sin(roll) * side
        w, h = width / 2, height / 2
        c = min(bevel, w * 0.6, h * 0.6)
        prof = np.array([(-w + c, -h), (w - c, -h), (w, -h + c), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, -h + c)])
        shift = self.rng.uniform(0, 3, 2)
        tone = self.tone() if tint is None else tint
        ends = np.array([a, a + along * 0.5 + lift * warp, b]) if warp else np.array([a, b])
        loops = np.array([e + prof[:, :1] * side + prof[:, 1:] * lift for e in ends])
        m = len(prof)
        around = np.concatenate([[0], np.cumsum(np.linalg.norm(np.roll(prof, -1, 0) - prof, axis=1))])
        run = np.linspace(0, length, len(ends))
        for i in range(len(ends) - 1):
            for j in range(m):
                k = (j + 1) % m
                e = prof[k] - prof[j]
                n = unit(e[1] * side - e[0] * lift)
                p = np.array([loops[i][j], loops[i][k], loops[i + 1][k], loops[i + 1][j]])
                f = np.array([(0, 1, 2), (0, 2, 3)])
                if np.dot(np.cross(p[1] - p[0], p[2] - p[0]), n) < 0:
                    f = f[:, ::-1]
                uv = np.array([(run[i], around[j]), (run[i], around[j + 1]), (run[i + 1], around[j + 1]), (run[i + 1], around[j])]) + shift
                self.add(p, np.tile(n, (4, 1)), f, mat, tone, uv=uv)
        for i, s in ((0, -1), (-1, 1)):
            loop = loops[i]
            uv = np.vstack([prof, [0, 0]]) + shift
            p = np.vstack([loop, loop.mean(0)])
            f = np.array([(j, (j + 1) % m, m) for j in range(m)])
            if np.dot(np.cross(p[1] - p[0], p[m] - p[0]), axis * s) < 0:
                f = f[:, ::-1]
            self.add(p, np.tile(axis * s, (m + 1, 1)), f, mat, np.asarray(tone) * 0.85, uv=uv)
        return self

    def rod(self, path, radius, mat=IRON, sides=6, tint=1.0, cap=True):
        """A round bar along a path; `radius` may change along it."""
        path = np.asarray(path, float)
        radius = np.broadcast_to(np.asarray(radius, float), (len(path),))
        tangent = unit(np.gradient(path, axis=0))
        ref = np.array([0.0, 0, 1]) if abs(tangent[0][2]) < 0.9 else np.array([1.0, 0, 0])
        loops = []
        for q, t, r in zip(path, tangent, radius):
            side = unit(np.cross(ref, t))
            lift = np.cross(t, side)
            ang = -np.arange(sides) / sides * 2 * math.pi
            loops.append(q + r * (np.cos(ang)[:, None] * side + np.sin(ang)[:, None] * lift))
        return self.tube(np.array(loops), mat, tint, cap)

    def tube(self, loops, mat, tint, cap):
        k, m = loops.shape[:2]
        centre = loops.mean(1, keepdims=True)
        n = unit(loops - centre)
        run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(centre[:, 0], axis=0), axis=1))])
        girth = np.linalg.norm(loops[0][1] - loops[0][0]) * m
        p, nn, uv, f = [], [], [], []
        for i in range(k):
            for j in range(m + 1):
                p.append(loops[i][j % m])
                nn.append(n[i][j % m])
                uv.append((run[i], girth * j / m))
        for i in range(k - 1):
            for j in range(m):
                a, b, c, d = i * (m + 1) + j, i * (m + 1) + j + 1, (i + 1) * (m + 1) + j + 1, (i + 1) * (m + 1) + j
                f += [(a, b, c), (a, c, d)]
        p, nn, f = np.array(p), np.array(nn), np.array(f)
        t = p[f[0]]
        if np.dot(np.cross(t[1] - t[0], t[2] - t[0]), nn[f[0]].sum(0)) < 0:
            f = f[:, ::-1]
        self.add(p, nn, f, mat, tint, uv=np.array(uv))
        if cap:
            for i, s in ((0, -1), (-1, 1)):
                d = unit(centre[i][0] - centre[1 if i == 0 else -2][0])
                if np.linalg.norm(loops[i][0] - centre[i][0]) > 1e-3:
                    self.fan(loops[i], d, mat, tint)
        return self


def hull(points):
    """Triangles of a small convex hull, outward."""
    p = np.asarray(points, float)
    n = len(p)
    mid = p.mean(0)
    tris = []
    for i in range(n):
        for j in range(i + 1, n):
            for k in range(j + 1, n):
                nrm = np.cross(p[j] - p[i], p[k] - p[i])
                d = (p - p[i]) @ nrm
                if (d <= 1e-9).all() or (d >= -1e-9).all():
                    tris.append((i, j, k) if np.dot(nrm, p[i] - mid) > 0 else (i, k, j))
    return np.array(tris)


def noise1(rng, count, octaves=3):
    """Smooth random numbers in about -1..1 at `count` places."""
    out = np.zeros(count)
    for o in range(octaves):
        knots = rng.uniform(-1, 1, 3 * 2**o + 2)
        out += np.interp(np.linspace(0, len(knots) - 1, count), np.arange(len(knots)), knots) / 2**o
    return out / 1.75


def arc(centre, radius, a0, a1, count):
    """Points of an arc in the x, y plane; angles in degrees."""
    t = np.radians(np.linspace(a0, a1, count))
    return np.stack([centre[0] + radius * np.cos(t), centre[1] + radius * np.sin(t)], 1)


def lancet(x, spring, span, count=9, sharp=1.0):
    """The two arcs of a pointed arch as one line from left to right. sharp = radius / span."""
    r = span * sharp
    half = span / 2
    top = math.degrees(math.acos((r - half) / r))
    left = arc((x - half + r, spring), r, 180, 180 - top, count)
    right = arc((x + half - r, spring), r, top, 0, count)
    return np.vstack([left, right[1:]])


def lancet_half(y, spring, span, sharp=1.0):
    """Half the width of the opening at height y."""
    if y <= spring:
        return span / 2
    r = span * sharp
    d = y - spring
    return max(0.0, math.sqrt(max(r * r - d * d, 0.0)) - (r - span / 2))
