"""Build the world's kit: gothic masonry, ironwork and timber, stone by stone.

    blender -b --factory-startup -P tools/blender/kit/build.py -- <out dir> [piece ...]

Writes into <out dir>:
    kit.forms  one mesh per piece (`forms.py`), vertex colour = tint, alpha = ambient occlusion
    kit.ron    height, reach, ground plan and fire of each piece
    sheet.jpg  every piece seen from the game's camera
    arms.jpg   what is held, worn and dropped
    large.jpg  what moves and is larger than that

The ground plan is taken from the finished mesh: `low` cells are filled between
0.30 m and 1.10 m (they stop feet), `tall` cells between 1.35 m and 1.75 m (they
stop sight and shots too). `foot` starts lower for what nobody walks over although it is
flat, such as a fire. Pieces marked `soft` stop nothing; pieces marked `held`
are held, worn or move: no ground lies under them.

`gives` says what becomes of a piece that hides the hero. Its upper part is taken away
above a height, `Cut(0.52)`, at which the mesh holds a surface that closes it; or it
`Goes` as a whole, because it hangs or nothing would close it; or it `Stays`, because it
is too slender or too low to hide anybody, or marked `stays`. Pieces marked `wide` hide only
with that share of their width: the crown of a tree is mostly air.
"""

import math
import multiprocessing as mp
import sys
import time
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import arms  # noqa: E402, F401  (adds its pieces)
import bastion  # noqa: E402, F401
import camp  # noqa: E402, F401
import nature  # noqa: E402, F401
import pieces  # noqa: E402
import ravens  # noqa: E402, F401
import relics  # noqa: E402, F401
import sculptures  # noqa: E402, F401
import worn  # noqa: E402, F401
from forms import write_forms  # noqa: E402
from shapes import BARK, GLOW, LID, PLANKS, SHADE, unit  # noqa: E402

CELL = 0.125
LOW = (0.30, 1.10)
TALL = (1.35, 1.75)
RAYS = 40
REACH = 1.7
# What is lower than this, or shows less than this many square metres of itself above it,
# hides nobody.
HIDES = (1.2, 0.8)
# Where the upper part of a piece may be taken away, and how wide the ways are that stay open
# through what is left.
FEET = np.arange(0.40, 0.63, 0.02)
GAP = 0.12


def occlusion(p, n, f, ground=True):
    """Share of the sky each vertex sees, with the ground below it."""
    from mathutils import Vector
    from mathutils.bvhtree import BVHTree

    tree = BVHTree.FromPolygons([Vector(v) for v in p], [tuple(map(int, t)) for t in f])
    i = np.arange(RAYS) + 0.5
    r, t = np.sqrt(i / RAYS), i * 2.399963
    lobe = np.stack([r * np.cos(t), r * np.sin(t), np.sqrt(1 - i / RAYS)], 1)
    out = np.empty(len(p))
    for k, (v, nrm) in enumerate(zip(p, n)):
        ref = np.array([0, 1.0, 0]) if abs(nrm[1]) < 0.9 else np.array([1.0, 0, 0])
        side = unit(np.cross(ref, nrm))
        dirs = lobe @ np.stack([side, np.cross(nrm, side), nrm])
        at = v + nrm * 0.025
        o, dark = Vector(at), 0.0
        for d in dirs:
            reach = REACH
            if ground and d[1] < -1e-3:
                reach = min(reach, max(at[1], 0.0) / -d[1])
            hit = tree.ray_cast(o, Vector(d), reach)
            far = hit[3] if hit[0] is not None else (reach if reach < REACH else None)
            if far is not None:
                dark += 1 - far / REACH
        out[k] = 1 - dark / RAYS
    return np.clip(out, 0.08, 1.0)


def touched(p, f, low, high, axes, cell):
    """Cells of a grid over two axes that the surface touches between two heights."""
    a, b, c = p[f[:, 0]], p[f[:, 1]], p[f[:, 2]]
    keep = (np.minimum.reduce([a[:, 1], b[:, 1], c[:, 1]]) < high) & (np.maximum.reduce([a[:, 1], b[:, 1], c[:, 1]]) > low)
    cells = set()
    for q, r, s in zip(a[keep], b[keep], c[keep]):
        n = max(1, int(max(np.linalg.norm(r - q), np.linalg.norm(s - q), np.linalg.norm(s - r)) / 0.04))
        i, j = np.meshgrid(np.arange(n + 1), np.arange(n + 1))
        ok = i + j <= n
        u, v = i[ok] / n, j[ok] / n
        pts = q + u[:, None] * (r - q) + v[:, None] * (s - q)
        pts = pts[(pts[:, 1] > low) & (pts[:, 1] < high)]
        cells.update(map(tuple, np.floor(pts[:, axes] / cell).astype(int)))
    return cells


def band(p, f, low, high):
    """Cells of the ground plan that the surface touches between two heights, hollows filled."""
    cells = touched(p, f, low, high, [0, 2], CELL)
    if not cells:
        return None
    ij = np.array(sorted(cells))
    lo, hi = ij.min(0) - 1, ij.max(0) + 1
    grid = np.zeros(hi - lo + 1, bool)
    grid[tuple((ij - lo).T)] = True
    free, stack = np.zeros_like(grid), [(0, 0)]
    free[0, 0] = True
    while stack:
        x, z = stack.pop()
        for dx, dz in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            i, j = x + dx, z + dz
            if 0 <= i < grid.shape[0] and 0 <= j < grid.shape[1] and not grid[i, j] and not free[i, j]:
                free[i, j] = True
                stack.append((i, j))
    return lo, ~free


def plan(p, f, foot):
    low, tall = band(p, f, foot, LOW[1]), band(p, f, *TALL)
    if low is None and tall is None:
        return None
    parts = [q for q in (low, tall) if q is not None]
    lo = np.min([q[0] for q in parts], 0)
    hi = np.max([q[0] + q[1].shape for q in parts], 0)
    out = {"x": int(lo[0]), "z": int(lo[1]), "w": int(hi[0] - lo[0]), "h": int(hi[1] - lo[1])}
    for key, q in (("low", low), ("tall", tall)):
        grid = np.zeros(hi - lo, bool)
        if q is not None:
            at = q[0] - lo
            grid[at[0] : at[0] + q[1].shape[0], at[1] : at[1] + q[1].shape[1]] = q[1]
        if key == "low" and tall is not None:  # what stops sight stops feet
            at = tall[0] - lo
            grid[at[0] : at[0] + tall[1].shape[0], at[1] : at[1] + tall[1].shape[1]] |= tall[1]
        out[key] = "/".join("".join("#" if grid[x, z] else "." for x in range(grid.shape[0])) for z in range(grid.shape[1]))
    return out


def level(p, f, y):
    """Where a mesh meets a level: the ends (x, -z) of short lines that have the inside on
    their left, and the faces they lie in."""
    over = p[f][:, :, 1] > y
    cut = np.flatnonzero(over.any(1) & ~over.all(1))
    over = over[cut]
    lone = np.where(over.sum(1) == 1, over.argmax(1), (~over).argmax(1))
    a, b, c = (p[f[cut, (lone + k) % 3]] for k in range(3))
    meet = lambda q: a + (q - a) * ((y - a[:, 1]) / (q[:, 1] - a[:, 1]))[:, None]
    ends = np.stack([meet(b), meet(c)], 1)
    down = over.sum(1) == 2
    ends[down] = ends[down][:, ::-1]
    return ends[:, :, [0, 2]] * (1, -1), cut


def closed(p, f, y):
    """The surface that closes a piece at a level: corners, triangles, and for each of these
    the face of the piece it lies closest to. Joints and hollows are closed as well, ways
    through it stay open. None if the piece is a mere skin there."""
    from mathutils.geometry import delaunay_2d_cdt

    ends, faces = level(p, f, y)
    long = np.linalg.norm(ends[:, 1] - ends[:, 0], axis=1) > 1e-4
    ends, faces = ends[long], faces[long]
    if len(ends) < 3:
        return None
    corners, ids = np.unique(np.round(ends.reshape(-1, 2), 4), axis=0, return_inverse=True)
    at, _, tris, *_ = delaunay_2d_cdt([tuple(c) for c in corners], [tuple(map(int, e)) for e in ids.reshape(-1, 2)], [], 0, 1e-4)
    at, tris = np.array([tuple(v) for v in at]), np.array([t for t in tris if len(t) == 3], int).reshape(-1, 3)
    u, v = at[tris[:, 1]] - at[tris[:, 0]], at[tris[:, 2]] - at[tris[:, 0]]
    area = (u[:, 0] * v[:, 1] - u[:, 1] * v[:, 0]) / 2
    tris[area < 0] = tris[area < 0][:, ::-1]
    middle, area = at[tris].mean(1), np.abs(area)
    solid, near = np.zeros(len(tris), bool), np.zeros(len(tris), int)
    for some in np.array_split(np.arange(len(tris)), len(tris) // 256 + 1):
        # How often the outline goes around a triangle, and which part of it is closest.
        a, b = (ends[None, :, k] - middle[some, None] for k in (0, 1))
        around = np.arctan2(a[..., 0] * b[..., 1] - a[..., 1] * b[..., 0], (a * b).sum(-1)).sum(1)
        solid[some] = around > math.pi
        near[some] = np.linalg.norm(a + b, axis=2).argmin(1)
    # The open comes in from outside wherever a hand fits through.
    beside = {}
    for t, tri in enumerate(tris):
        for k in range(3):
            beside.setdefault(tuple(sorted((tri[k], tri[(k + 1) % 3]))), []).append(t)
    way = lambda e, t: not solid[t] and np.linalg.norm(at[e[0]] - at[e[1]]) > GAP
    outside = {ts[0] for e, ts in beside.items() if len(ts) == 1 and way(e, ts[0])}
    stack = list(outside)
    while stack:
        tri = tris[stack.pop()]
        for k in range(3):
            e = tuple(sorted((tri[k], tri[(k + 1) % 3])))
            new = [t for t in beside[e] if t not in outside and way(e, t)]
            outside.update(new)
            stack.extend(new)
    keep = np.array([t not in outside for t in range(len(tris))])
    if area[solid].sum() < 0.35 * area[keep].sum() or not solid.any():
        return None
    return at, tris[keep], faces[near[keep]]


def foot(p, f):
    """The height at which the upper part of a piece is taken away, and the surface that
    closes it there: where there is least of it, such as in a joint."""

    def filled(y):
        a, b = level(p, f, y)[0].transpose(1, 0, 2)
        return (a[:, 0] * b[:, 1] - a[:, 1] * b[:, 0]).sum() / 2

    y = min(FEET, key=filled)
    shut = closed(p, f, y)
    return shut and (y, shut)


def gives(p, f, mat):
    """What a piece does when it hides the hero, and the surface that closes it then."""
    low, least = HIDES
    if p[:, 1].max() < low or mat[:, 0].min() == SHADE:
        return "Stays", None
    seen = [len(touched(p, f, low / 2, 99, [k, 1], 0.05)) * 0.05**2 for k in (0, 2)]
    if sum(seen) / 2 < least:
        return "Stays", None
    shut = foot(p, f) if p[:, 1].min() < 0.3 else None
    return ("Goes", None) if shut is None else (f"Cut({shut[0]:.2f})", shut)


def with_lid(shut, p, nrm, uv, tint, mat, f, ao):
    """Puts the surface that closes a piece into its mesh. Each part of it goes on with the
    stone it cuts; of a trunk one sees the wood."""
    y, (at, tris, near) = shut
    kind, shade = mat[f[near, 0]].copy(), tint[f[near, 0]].copy()
    wood = kind[:, 0] == BARK
    kind[wood], shade[wood] = (PLANKS, 0.5), 0.8
    kind[:, 0] += LID
    # Corners are shared as far as the stone goes on.
    look = np.concatenate([kind, shade], axis=1)
    _, looks = np.unique(look, axis=0, return_inverse=True)
    corners = np.column_stack([tris.ravel(), np.repeat(looks.ravel(), 3)])
    _, first, new = np.unique(corners, axis=0, return_index=True, return_inverse=True)
    flat, of, count = at[corners[first, 0]], first // 3, len(first)
    return (np.concatenate([p, np.column_stack([flat[:, 0], np.full(count, y), -flat[:, 1]])]), np.concatenate([nrm, np.tile((0.0, 1.0, 0.0), (count, 1))]),
            np.concatenate([uv, flat]), np.concatenate([tint, shade[of]]), np.concatenate([mat, kind[of]]), np.concatenate([f, new.reshape(-1, 3) + len(p)]),
            np.concatenate([ao, np.ones(count)]))


def work(name):
    out = []
    for n, mesh, meta in pieces.build(name):
        p, nrm, uv, tint, mat, f = mesh.arrays()
        p = np.round(p * 2048) / 2048
        a, b, c = p[f[:, 0]], p[f[:, 1]], p[f[:, 2]]
        f = f[np.linalg.norm(np.cross(b - a, c - a), axis=1) > 1e-7]
        held = meta.get("held")
        ao = occlusion(p, nrm, f, not held)
        burning = mat[f[:, 0], 0] == GLOW
        if meta.get("flames") and burning.any():
            # Flames that can go out are a form of their own.
            ids, g = np.unique(f[burning], return_inverse=True)
            flames = (n + "_flames", p[ids], nrm[ids], uv[ids], tint[ids], mat[ids], g.reshape(-1, 3), ao[ids], None, "Stays", {"held": True})
            ids, g = np.unique(f[~burning], return_inverse=True)
            p, nrm, uv, tint, mat, ao, f = p[ids], nrm[ids], uv[ids], tint[ids], mat[ids], ao[ids], g.reshape(-1, 3)
            out.append(flames)
        shape = None if held or meta.get("soft") else plan(p, f, meta.get("foot", LOW[0]))
        way, shut = ("Stays", None) if held or meta.get("stays") else gives(p, f, mat)
        if shut:
            p, nrm, uv, tint, mat, f, ao = with_lid(shut, p, nrm, uv, tint, mat, f, ao)
        out.append((n, p, nrm, uv, tint, mat, f, ao, shape, way, meta))
    return out


def drawn(built):
    """What the file holds of each piece: every corner once, and the triangles between them."""
    fine = lambda v, steps: np.round(v * steps) / steps
    for _, p, nrm, uv, tint, mat, f, ao, *_ in built:
        colour = np.column_stack([np.clip(tint / 1.6, 0, 1), ao])
        rows = np.concatenate([p, fine(nrm, 127), fine(uv, 256), fine(mat, 256), fine(colour, 255)], axis=1).astype("<f4") + 0.0
        _, first, new = np.unique(rows, axis=0, return_index=True, return_inverse=True)
        order = np.argsort(first)
        p, nrm, uv, mat, colour = np.split(rows[first[order]], np.cumsum([3, 3, 2, 2]), axis=1)
        yield p, nrm, uv, mat, colour, np.argsort(order)[new.ravel()][f]


def write_ron(path, built):
    lines = ["// Written by tools/blender/kit/build.py. One row per 0.125 m of depth, one sign per 0.125 m of width.", "("]
    for i, (n, p, *_, shape, way, meta) in enumerate(built):
        reach = float(np.hypot(p[:, 0], p[:, 2]).max())
        lines.append(f'    "{n}": (mesh: {i}, height: {p[:, 1].max():.2f}, reach: {reach:.2f}, fire: {"Some((%s, %s, %s))" % tuple(map(float, meta["fire"])) if "fire" in meta else "None"}, gives: {way}, wide: {meta.get("wide", 1.0)}, plan: ' + ("None)," if shape is None else f"Some((x: {shape['x']}, z: {shape['z']}, w: {shape['w']}, h: {shape['h']},"))
        if shape:
            lines.append(f'        low: "{shape["low"]}",')
            lines.append(f'        tall: "{shape["tall"]}",')
            lines.append("    ))),")
    text = "\n".join(lines).replace("(\n    \"", "{\n    \"", 1) + "\n}\n"
    path.write_text(text)


SHOW = {  # colour, roughness, metal: only for the sheet
    0: (0.16, 0.8, 0), 1: (0.13, 0.8, 0), 2: (0.09, 0.9, 0), 3: (0.09, 0.8, 0), 4: (0.06, 0.9, 0), 5: (0.07, 0.6, 0), 6: (0.10, 0.45, 1),
    7: (0.45, 0.35, 1), 8: (1.0, 0.9, 0), 9: (0.65, 0.5, 0), 10: (0.35, 0.9, 0), 11: (0.5, 0.7, 0), 12: (0.9, 0.3, 1), 13: (0.4, 0.4, 0), 14: (0.22, 0.9, 0),
    15: (0.6, 0.3, 1), 16: (1.0, 0.9, 0), 17: (0.02, 1.0, 0),
}


def sheet(path, built, columns=9, dx=5.4, dy=6.6, view=42, yaw=38, foot=2.35):
    import bpy
    from mathutils import Matrix, Vector

    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    mats = {}
    for k, (value, rough, metal) in SHOW.items():
        m = bpy.data.materials.new(str(k))
        m.use_nodes = True
        nt = m.node_tree
        b = nt.nodes["Principled BSDF"]
        a = nt.nodes.new("ShaderNodeVertexColor")
        a.layer_name = "c"
        mix = nt.nodes.new("ShaderNodeVectorMath")
        mix.operation = "SCALE"
        mix.inputs["Scale"].default_value = value
        nt.links.new(a.outputs[0], mix.inputs[0])
        nt.links.new(mix.outputs[0], b.inputs["Base Color"])
        b.inputs["Roughness"].default_value, b.inputs["Metallic"].default_value = rough, metal
        if k in (8, 16):
            b.inputs["Emission Color"].default_value, b.inputs["Emission Strength"].default_value = (1, 0.25, 0.03, 1), 6
        mats[k] = m
    y_up = Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))
    rows = math.ceil(len(built) / columns)
    for i, (n, p, nrm, uv, tint, mat, f, ao, *_) in enumerate(built):
        me = bpy.data.meshes.new(n)
        me.from_pydata((p @ np.array(y_up.to_3x3()).T).tolist(), [], f.tolist())
        me.normals_split_custom_set_from_vertices((nrm @ np.array(y_up.to_3x3()).T).tolist())
        c = me.color_attributes.new("c", "FLOAT_COLOR", "POINT")
        c.data.foreach_set("color", np.column_stack([tint * ao[:, None], np.ones(len(p))]).astype(np.float32).ravel())
        kinds = sorted(set(mat[:, 0].astype(int)))
        for k in kinds:
            me.materials.append(mats[k])
        me.polygons.foreach_set("material_index", [kinds.index(int(mat[t[0], 0])) for t in f])
        o = bpy.data.objects.new(n, me)
        cell = Vector(((i % columns - (columns - 1) / 2) * dx, 0, (rows / 2 - i // columns - 0.5) * dy))
        # Turn the model instead of the camera: every piece from the same side.
        o.matrix_world = Matrix.Translation(cell) @ Matrix.Rotation(math.radians(view), 4, "X") @ Matrix.Rotation(math.radians(yaw), 4, "Z")
        sc.collection.objects.link(o)
        text = bpy.data.curves.new(n, "FONT")
        text.body, text.size, text.align_x = f"{n}  {len(f)}", dx * 0.063, "CENTER"
        t = bpy.data.objects.new(n + "_t", text)
        t.matrix_world = Matrix.Translation(cell + Vector((0, -6, -foot))) @ Matrix.Rotation(math.pi / 2, 4, "X")
        text.materials.append(mats[8])
        sc.collection.objects.link(t)
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy, sun.data.angle = 4.5, 0.05
    sun.rotation_euler = (math.radians(38), math.radians(-32), 0)
    sc.collection.objects.link(sun)
    sc.world = bpy.data.worlds.new("w")
    sc.world.use_nodes = True
    sc.world.node_tree.nodes["Background"].inputs[0].default_value = (0.28, 0.36, 0.5, 1)
    sc.world.node_tree.nodes["Background"].inputs[1].default_value = 0.55
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.data.type, cam.data.ortho_scale = "ORTHO", max(columns * dx, rows * dy)
    cam.location, cam.rotation_euler = (0, -60, 0.6), (math.pi / 2, 0, 0)
    sc.collection.objects.link(cam)
    sc.camera = cam
    sc.render.engine = "CYCLES"
    sc.cycles.device, sc.cycles.samples, sc.cycles.use_denoising = "CPU", 24, True
    sc.render.resolution_x = round(columns * dx * 48 * 5.4 / dx)
    sc.render.resolution_y = round(rows * dy * 48 * 5.4 / dx)
    sc.view_settings.view_transform = "AgX"
    sc.view_settings.exposure = 1.2
    sc.render.image_settings.file_format, sc.render.image_settings.quality = "JPEG", 84
    sc.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def main():
    args = sys.argv[sys.argv.index("--") + 1 :]
    out = Path(args[0])
    out.mkdir(parents=True, exist_ok=True)
    names = args[1:] or list(pieces.PIECES)
    start = time.time()
    with mp.get_context("fork").Pool(10) as pool:
        built = [b for group in pool.imap(work, names) for b in group]
    print(f"built {len(built)} pieces, {sum(len(b[6]) for b in built)} triangles, {sum(len(b[1]) for b in built)} vertices in {time.time() - start:.0f} s", flush=True)
    write_forms(out / "kit.forms", list(drawn(built)))
    write_ron(out / "kit.ron", built)
    print("kit.forms", (out / "kit.forms").stat().st_size // 1024, "KB", flush=True)
    held = [b for b in built if b[-1].get("held")]
    large = [b for b in held if np.ptp(b[1], 0).max() > 2.4]
    small = [b for b in held if np.ptp(b[1], 0).max() <= 2.4]
    for name, group, look in (
        ("sheet", [b for b in built if not b[-1].get("held") and b[5][:, 0].min() != SHADE], {}),
        ("arms", small, dict(dx=1.7, dy=3.0, view=8, yaw=24, foot=1.4)),
        ("large", large, dict(columns=3, dx=8.6, dy=8.8, view=8, yaw=24, foot=4.3)),
    ):
        if group:
            sheet(out / f"{name}.jpg", group, **look)
    print(f"done in {time.time() - start:.0f} s", flush=True)


main()
