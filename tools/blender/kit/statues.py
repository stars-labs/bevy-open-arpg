"""Reduce the sculpted figures of stone and keep their forms for the kit.

    blender -b --factory-startup -P tools/blender/kit/statues.py -- <dir with the .glb files>

Writes statues.npz beside this file: for each name its points (metres, y up, foot on
y = 0, middle on the origin, the face towards +z), their normals and triangles. Only the
forms are used; the stone comes from the kit's own texture arrays. How the figures were
made stands in docs/ASSET_SOURCES.md.
"""

import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE))
from scans import reduce  # noqa: E402

# name: (triangles, height in metres)
STATUES = {"saint": (9000, 2.6), "mourner": (9000, 1.5), "obelisk": (4000, 3.6), "fallenhead": (7000, 1.5)}


def load(path):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(path))
    points, faces, base = [], [], 0
    for ob in [o for o in bpy.context.scene.objects if o.type == "MESH"]:
        ob.data.calc_loop_triangles()
        p = np.array([ob.matrix_world @ v.co for v in ob.data.vertices])
        points.append(np.stack([p[:, 0], p[:, 2], -p[:, 1]], 1))
        faces.append(np.array([t.vertices for t in ob.data.loop_triangles]) + base)
        base += len(p)
    return np.vstack(points), np.vstack(faces)


def fine_normals(p, fine, faces):
    """Directions of the full form at the points of the reduced one."""
    face = np.cross(fine[faces[:, 1]] - fine[faces[:, 0]], fine[faces[:, 2]] - fine[faces[:, 0]])
    tree = BVHTree.FromPolygons(fine.tolist(), faces.tolist())
    size = np.ptp(fine, axis=0).max()
    out = np.zeros_like(p)
    for k, at in enumerate(p):
        for _, _, index, _ in tree.find_nearest_range(at.tolist(), size * 0.008) or [tree.find_nearest(at.tolist())]:
            out[k] += face[index]
    return out / np.maximum(np.linalg.norm(out, axis=1, keepdims=True), 1e-12)


def main():
    source = Path(sys.argv[sys.argv.index("--") + 1])
    out = {}
    for name, (target, height) in STATUES.items():
        fine, faces = load(source / f"{name}.glb")
        fine *= height / np.ptp(fine[:, 1])
        middle = (fine.min(0) + fine.max(0)) / 2
        fine -= [middle[0], fine[:, 1].min(), middle[2]]
        p, f = reduce(fine, faces, target)
        n = fine_normals(p, fine, faces)
        out |= {name + "_p": p.astype(np.float32), name + "_n": n.astype(np.float32), name + "_f": f.astype(np.uint16)}
        print(f"{name:12} {len(faces):7} -> {len(f):5} triangles, size {np.round(np.ptp(p, axis=0), 2)}", flush=True)
    np.savez_compressed(HERE / "statues.npz", **out)
    print("statues.npz", (HERE / "statues.npz").stat().st_size // 1024, "KB")


if __name__ == "__main__":
    main()
