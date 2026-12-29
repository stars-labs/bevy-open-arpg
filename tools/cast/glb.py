"""Reading glb files, and turns written in the ways the tools of this folder need."""

import json
import struct
from pathlib import Path

import numpy as np

BONES = ["pelvis", "spine_01", "spine_02", "spine_03", "neck_01", "head"] + [
    f"{n}_{s}" for s in "lr" for n in ("clavicle", "upperarm", "lowerarm", "hand", "thigh", "calf", "foot", "ball")
]


class Glb:
    def __init__(self, path):
        raw = Path(path).read_bytes()
        length = struct.unpack_from("<I", raw, 12)[0]
        self.doc = json.loads(raw[20 : 20 + length])
        self.blob = raw[20 + length + 8 :]
        self.nodes = self.doc["nodes"]
        self.index = {n.get("name"): i for i, n in enumerate(self.nodes)}
        self.parent = {c: i for i, n in enumerate(self.nodes) for c in n.get("children", [])}

    def read(self, i):
        a = self.doc["accessors"][i]
        v = self.doc["bufferViews"][a["bufferView"]]
        kind = {5126: "<f4", 5125: "<u4", 5123: "<u2", 5122: "<i2", 5121: "u1", 5120: "i1"}[a["componentType"]]
        width = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}[a["type"]]
        start = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        size = np.dtype(kind).itemsize * width
        stride = v.get("byteStride", size)
        rows = np.lib.stride_tricks.as_strided(np.frombuffer(self.blob, np.uint8, stride * (a["count"] - 1) + size, start), (a["count"], size), (stride, 1))
        out = np.frombuffer(rows.tobytes(), kind).reshape(a["count"], width)
        return out.astype(np.float32) / np.iinfo(kind).max if a.get("normalized") else out


def matrix(q, t):
    x, y, z, w = q
    m = np.eye(4)
    m[:3, :3] = [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)], [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)], [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]
    m[:3, 3] = t
    return m


def rotation(m):
    """Quaternion of a rotation matrix."""
    k = np.array([[m[0, 0] - m[1, 1] - m[2, 2], 0, 0, 0], [m[0, 1] + m[1, 0], m[1, 1] - m[0, 0] - m[2, 2], 0, 0], [m[0, 2] + m[2, 0], m[1, 2] + m[2, 1], m[2, 2] - m[0, 0] - m[1, 1], 0], [m[2, 1] - m[1, 2], m[0, 2] - m[2, 0], m[1, 0] - m[0, 1], m[0, 0] + m[1, 1] + m[2, 2]]]) / 3
    _, v = np.linalg.eigh(k)
    return v[:, -1]


def above(glb, bone):
    """What stands between the bones and the world: the armature and the root bone."""
    m, node = np.eye(4), glb.parent.get(glb.index[bone])
    while node is not None:
        n = glb.nodes[node]
        m = matrix(n.get("rotation", (0, 0, 0, 1)), n.get("translation", (0, 0, 0))) @ m
        node = glb.parent.get(node)
    return m
