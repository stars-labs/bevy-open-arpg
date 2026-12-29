"""Build the world's kit: gothic masonry, ironwork and timber, stone by stone.

    blender -b --factory-startup -P tools/blender/kit/build.py -- <out dir> [piece ...]

Writes into <out dir>:
    kit.glb    one mesh per piece, vertex colour = tint, alpha = ambient occlusion
    kit.ron    height, reach, ground plan and fire of each piece
    sheet.jpg  every piece seen from the game's camera
    arms.jpg   what is held, worn and dropped
    large.jpg  what moves and is larger than that

The ground plan is taken from the finished mesh: `low` cells are filled between
0.30 m and 1.10 m (they stop feet), `tall` cells between 1.35 m and 1.75 m (they
stop sight and shots too). `foot` starts lower for what nobody walks over although it is
flat, such as a fire. Pieces marked `soft` stop nothing; pieces marked `held`
are held, worn or move: no ground lies under them. Pieces marked `opens` are taken
away in part where they would hide the hero, as walls are.
"""

import json
import math
import multiprocessing as mp
import struct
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
from shapes import GLOW, SHADE, unit  # noqa: E402

CELL = 0.125
LOW = (0.30, 1.10)
TALL = (1.35, 1.75)
RAYS = 40
REACH = 1.7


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


def band(p, f, low, high):
    """Cells of the ground plan that the surface touches between two heights, hollows filled."""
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
        cells.update(map(tuple, np.floor(pts[:, [0, 2]] / CELL).astype(int)))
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
            flames = (n + "_flames", p[ids], nrm[ids], uv[ids], tint[ids], mat[ids], g.reshape(-1, 3), ao[ids], None, {"held": True})
            ids, g = np.unique(f[~burning], return_inverse=True)
            p, nrm, uv, tint, mat, ao, f = p[ids], nrm[ids], uv[ids], tint[ids], mat[ids], ao[ids], g.reshape(-1, 3)
            out.append(flames)
        out.append((n, p, nrm, uv, tint, mat, f, ao, None if held or meta.get("soft") else plan(p, f, meta.get("foot", LOW[0])), meta))
    return out


def write_glb(path, built):
    blob, views, accessors, meshes = bytearray(), [], [], []

    def put(data, kind, component, target, count, **extra):
        while len(blob) % 4:
            blob.append(0)
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data), "target": target})
        blob.extend(data)
        accessors.append({"bufferView": len(views) - 1, "componentType": component, "count": count, "type": kind, **extra})
        return len(accessors) - 1

    for n, p, nrm, uv, tint, mat, f, ao, _, meta in built:
        count = len(p)
        colour = np.column_stack([np.clip(tint / 1.6, 0, 1), ao])
        # Kind of surface and seed. What is low stays whole between the hero and the camera: a quarter more.
        # What is marked `opens` opens whatever it is made of: a quarter less.
        mat = mat + [-0.25 if meta.get("opens") else 0.25 if p[:, 1].max() < 1.52 else 0.0, 0.0]
        attributes = {
            "POSITION": put(p.astype("<f4").tobytes(), "VEC3", 5126, 34962, count, min=p.min(0).tolist(), max=p.max(0).tolist()),
            "NORMAL": put((np.round(nrm * 127) / 127).astype("<f4").tobytes(), "VEC3", 5126, 34962, count),
            "TEXCOORD_0": put((np.round(uv * 256) / 256).astype("<f4").tobytes(), "VEC2", 5126, 34962, count),
            "TEXCOORD_1": put((np.round(mat * 256) / 256).astype("<f4").tobytes(), "VEC2", 5126, 34962, count),
            "COLOR_0": put((colour * 255 + 0.5).astype("u1").tobytes(), "VEC4", 5121, 34962, count, normalized=True),
        }
        wide = count > 65535
        index = put(f.astype("<u4" if wide else "<u2").tobytes(), "SCALAR", 5125 if wide else 5123, 34963, f.size)
        meshes.append({"name": n, "primitives": [{"attributes": attributes, "indices": index}]})
    while len(blob) % 4:
        blob.append(0)
    doc = {
        "asset": {"version": "2.0", "generator": "tools/blender/kit/build.py"},
        "scene": 0,
        "scenes": [{"nodes": list(range(len(meshes)))}],
        "nodes": [{"name": m["name"], "mesh": i} for i, m in enumerate(meshes)],
        "meshes": meshes, "accessors": accessors, "bufferViews": views, "buffers": [{"byteLength": len(blob)}],
    }
    head = json.dumps(doc, separators=(",", ":")).encode()
    head += b" " * (-len(head) % 4)
    path.write_bytes(struct.pack("<III", 0x46546C67, 2, 28 + len(head) + len(blob)) + struct.pack("<II", len(head), 0x4E4F534A) + head + struct.pack("<II", len(blob), 0x004E4942) + bytes(blob))


def write_ron(path, built):
    lines = ["// Written by tools/blender/kit/build.py. One row per 0.125 m of depth, one sign per 0.125 m of width.", "("]
    for i, (n, p, *_, shape, meta) in enumerate(built):
        reach = float(np.hypot(p[:, 0], p[:, 2]).max())
        lines.append(f'    "{n}": (mesh: {i}, height: {p[:, 1].max():.2f}, reach: {reach:.2f}, fire: {"Some((%s, %s, %s))" % tuple(map(float, meta["fire"])) if "fire" in meta else "None"}, plan: ' + ("None)," if shape is None else f"Some((x: {shape['x']}, z: {shape['z']}, w: {shape['w']}, h: {shape['h']},"))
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
    write_glb(out / "kit.glb", built)
    write_ron(out / "kit.ron", built)
    print("kit.glb", (out / "kit.glb").stat().st_size // 1024, "KB", flush=True)
    held = [b for b in built if b[9].get("held")]
    large = [b for b in held if np.ptp(b[1], 0).max() > 2.4]
    small = [b for b in held if np.ptp(b[1], 0).max() <= 2.4]
    for name, group, look in (
        ("sheet", [b for b in built if not b[9].get("held") and b[5][:, 0].min() != SHADE], {}),
        ("arms", small, dict(dx=1.7, dy=3.0, view=8, yaw=24, foot=1.4)),
        ("large", large, dict(columns=3, dx=8.6, dy=8.8, view=8, yaw=24, foot=4.3)),
    ):
        if group:
            sheet(out / f"{name}.jpg", group, **look)
    print(f"done in {time.time() - start:.0f} s", flush=True)


main()
