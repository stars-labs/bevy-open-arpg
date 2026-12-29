"""Fetch scanned rocks, roots and trunks (Poly Haven, CC0) and keep their reduced forms for the kit.

    blender -b --factory-startup -P tools/blender/kit/scans.py -- <cache dir>

Writes scans.npz beside this file: for each name its points (metres, y up, foot on
y = 0, middle on the origin) and triangles. Only the forms are used; the surfaces
come from the kit's own texture arrays.
"""

import json
import subprocess
import sys
from pathlib import Path

import bpy
import numpy as np

HERE = Path(__file__).parent
AGENT = "asset-fetch/1.0"

# name: (asset, triangles, part of the asset by name or None for everything)
SCANS = {
    "boulder": ("boulder_01", 900),
    "rock_a": ("namaqualand_boulder_02", 900),
    "rock_b": ("namaqualand_boulder_03", 900),
    "rock_c": ("namaqualand_boulder_04", 900),
    "rock_d": ("namaqualand_boulder_05", 900),
    "rock_e": ("rock_07", 700),
    "rock_f": ("rock_09", 700),
    "crag_a": ("namaqualand_cliff_01", 2600),
    "crag_b": ("namaqualand_cliff_02", 2600),
    "crag_c": ("coastal_cliff_01", 2600),
    "stump": ("tree_stump_01", 1200),
    "stump_b": ("tree_stump_02", 1200),
    "log": ("dead_tree_trunk", 1400),
    "log_b": ("dead_tree_trunk_02", 1400),
    "roots": ("root_cluster_01", 1800),
    "roots_b": ("root_cluster_02", 1800),
}


def fetch(url, path):
    if not path.exists() or path.stat().st_size == 0:
        path.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["curl", "-sf", "--retry", "5", "--retry-all-errors", "-m", "300", "-A", AGENT, url, "-o", str(path)], check=True)
    return path


def geometry(cache, asset):
    """Points and triangles straight from the glTF, without its textures."""
    listing = json.loads(fetch(f"https://api.polyhaven.com/files/{asset}", cache / f"{asset}.json").read_text())
    entry = listing["gltf"]["1k"]["gltf"]
    doc = json.loads(fetch(entry["url"], cache / asset / f"{asset}.gltf").read_text())
    blobs = [fetch(entry["include"][b["uri"]]["url"], cache / asset / b["uri"]).read_bytes() for b in doc["buffers"]]

    def read(index):
        a = doc["accessors"][index]
        v = doc["bufferViews"][a["bufferView"]]
        kind = {5126: "<f4", 5125: "<u4", 5123: "<u2", 5121: "u1"}[a["componentType"]]
        width = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[a["type"]]
        start = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        size = np.dtype(kind).itemsize * width
        stride = v.get("byteStride", size)
        raw = np.frombuffer(blobs[v["buffer"]], np.uint8)[start : start + stride * (a["count"] - 1) + size]
        rows = np.lib.stride_tricks.as_strided(raw, (a["count"], size), (stride, 1))
        return np.frombuffer(rows.tobytes(), kind).reshape(a["count"], width)

    points, faces, base = [], [], 0

    def visit(node, at):
        nonlocal base
        n = doc["nodes"][node]
        local = np.eye(4)
        if "matrix" in n:
            local = np.array(n["matrix"], float).reshape(4, 4).T
        else:
            x, y, z, w = n.get("rotation", (0, 0, 0, 1))
            r = np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)], [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)], [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])
            local[:3, :3] = r * np.array(n.get("scale", (1, 1, 1)))
            local[:3, 3] = n.get("translation", (0, 0, 0))
        world = at @ local
        if "mesh" in n:
            for prim in doc["meshes"][n["mesh"]]["primitives"]:
                p = read(prim["attributes"]["POSITION"]).astype(float)
                points.append(p @ world[:3, :3].T + world[:3, 3])
                faces.append(read(prim["indices"]).reshape(-1, 3).astype(int) + base)
                base += len(p)
        for child in n.get("children", ()):
            visit(child, world)

    for root in doc["scenes"][doc.get("scene", 0)]["nodes"]:
        visit(root, np.eye(4))
    return np.vstack(points), np.vstack(faces)


def reduce(points, faces, target):
    me = bpy.data.meshes.new("scan")
    me.from_pydata(points.tolist(), [], faces.tolist())
    ob = bpy.data.objects.new("scan", me)
    bpy.context.scene.collection.objects.link(ob)
    weld = ob.modifiers.new("weld", "WELD")
    weld.merge_threshold = float(np.ptp(points, axis=0).max()) * 2e-4
    thin = ob.modifiers.new("thin", "DECIMATE")
    thin.ratio = min(1.0, target / len(faces))
    done = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    done.calc_loop_triangles()
    p = np.array([v.co for v in done.vertices])
    f = np.array([t.vertices for t in done.loop_triangles])
    bpy.data.objects.remove(ob)
    used = np.unique(f)
    index = np.full(len(p), -1)
    index[used] = np.arange(len(used))
    return p[used], index[f]


def main():
    cache = Path(sys.argv[sys.argv.index("--") + 1])
    out = {}
    for name, (asset, target) in SCANS.items():
        p, f = geometry(cache, asset)
        size = np.ptp(p, axis=0)
        full = len(f)
        p, f = reduce(p, f, target)
        middle = (p.min(0) + p.max(0)) / 2
        p = p - [middle[0], p[:, 1].min(), middle[2]]
        out[name + "_p"], out[name + "_f"] = p.astype(np.float32), f.astype(np.uint16)
        print(f"{name:8} {asset:24} {full:7} -> {len(f):5} triangles, {len(p):5} points, size {np.round(size, 2)}", flush=True)
    np.savez_compressed(HERE / "scans.npz", **out)
    print("scans.npz", (HERE / "scans.npz").stat().st_size // 1024, "KB")


if __name__ == "__main__":
    main()
