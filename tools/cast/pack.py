"""Store figures and clips in the two small formats the game reads.

    python3 tools/cast/pack.py figure name.glb name.fig
    python3 tools/cast/pack.py moves clips.glb moves.bin

Both start with four letters, the length of a RON header, and the header. Then follow

    figure  per vertex: position 3 x f32, normal 3 x i8 + 0, layout 2 x u16, joints 4 x u8,
            weights 4 x u8; then the triangles as 3 x u16
    moves   per frame: place of the hips 3 x i16 (1/8192 m), then one rotation per bone
            4 x i16
"""

import json
import struct
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))

BONES = ["pelvis", "spine_01", "spine_02", "spine_03", "neck_01", "head"] + [
    f"{n}_{s}" for s in "lr" for n in ("clavicle", "upperarm", "lowerarm", "hand", "thigh", "calf", "foot", "ball")
]
FPS = 30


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


def write(path, magic, header, *parts):
    text = header.encode()
    Path(path).write_bytes(magic + struct.pack("<I", len(text)) + text + b"".join(parts))
    print("STORED", path, Path(path).stat().st_size)


def above(glb, bone):
    """What stands between the bones and the world: the armature and the root bone."""
    m, node = np.eye(4), glb.parent.get(glb.index[bone])
    while node is not None:
        n = glb.nodes[node]
        m = matrix(n.get("rotation", (0, 0, 0, 1)), n.get("translation", (0, 0, 0))) @ m
        node = glb.parent.get(node)
    return m


def figure(source, out):
    glb = Glb(source)
    skin = glb.doc["skins"][0]
    names = [glb.nodes[j]["name"] for j in skin["joints"]]
    inverse = glb.read(skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
    primitive = glb.doc["meshes"][0]["primitives"][0]
    get = lambda key: glb.read(primitive["attributes"][key])
    p, n, uv, j, w = get("POSITION"), get("NORMAL"), get("TEXCOORD_0"), get("JOINTS_0"), get("WEIGHTS_0")
    faces = glb.read(primitive["indices"]).reshape(-1, 3)
    assert len(p) < 65536, "too many points for short indices"
    order = np.array([BONES.index(name) if name in BONES else 0 for name in names])
    j = order[j.astype(int)]
    w = np.round(w / w.sum(1, keepdims=True) * 255).astype(int)
    w[np.arange(len(w)), w.argmax(1)] += 255 - w.sum(1)
    rest = [np.linalg.inv(inverse[names.index(b)]) for b in BONES]
    # The cloak hangs from the shoulders: the highest points of the back between them, seen from behind.
    left, right = rest[BONES.index("upperarm_l")][:3, 3], rest[BONES.index("upperarm_r")][:3, 3]
    span, level = abs(left[0] - right[0]) * 0.5, (left[1] + right[1]) / 2
    cape = []
    for i in range(9):
        x = (i / 8 * 2 - 1) * span * 1.02
        near = (np.abs(p[:, 0] - x) < span * 0.16) & (p[:, 1] > level - 0.10) & (p[:, 1] < level + 0.075) & (n[:, 2] < 0.2)
        spot = p[near][p[near][:, 2].argmin()] if near.any() else np.array([x, level, -0.1])
        cape.append((x, min(float(spot[1]), level + 0.05), float(spot[2]) - 0.012))
    vec = lambda v: "(" + ",".join(f"{float(x):.5f}" for x in v) + ")"
    header = "(vertices:%d,triangles:%d,rest:[%s],cape:[%s])" % (len(p), len(faces), ",".join(f"({vec(m[:3, 3])},{vec(rotation(m))})" for m in rest), ",".join(vec(c) for c in cape))
    rows = np.zeros(len(p), np.dtype([("p", "<f4", 3), ("n", "i1", 4), ("t", "<u2", 2), ("j", "u1", 4), ("w", "u1", 4)]))
    rows["p"], rows["n"][:, :3], rows["t"], rows["j"], rows["w"] = p, np.round(n * 127), np.round(np.clip(uv, 0, 1) * 65535), j, w
    write(out, b"FIGR", header, rows.tobytes(), faces.astype("<u2").tobytes())


def moves(source, out):
    from moves import MOVES

    glb = Glb(source)
    held = above(glb, "pelvis")
    turn = held[:3, :3]
    rest = {b: glb.nodes[glb.index[b]] for b in BONES}
    clips, frames, first = [], [], 0
    for animation in glb.doc["animations"]:
        name = animation["name"].split("_Armature")[0]
        if name not in MOVES:
            continue
        move = MOVES[name]
        tracks, length = {}, 0.0
        for channel in animation["channels"]:
            bone = glb.nodes[channel["target"]["node"]]["name"]
            sampler = animation["samplers"][channel["sampler"]]
            times = glb.read(sampler["input"])[:, 0]
            length = max(length, float(times[-1]))
            tracks[bone, channel["target"]["path"]] = times, glb.read(sampler["output"])
        begin, finish = move.start * length, move.end * length
        count = max(int(round((finish - begin) * FPS)), 1) + 1
        at = begin + np.arange(count) / (count - 1) * (finish - begin)

        def sample(bone, path, plain):
            if (bone, path) not in tracks:
                return np.tile(np.array(plain, float), (count, 1))
            times, values = tracks[bone, path]
            if path == "rotation":
                values = values.astype(float).copy()
                for i in range(1, len(values)):
                    if values[i] @ values[i - 1] < 0:
                        values[i] *= -1
            out = np.stack([np.interp(at, times, values[:, c]) for c in range(values.shape[1])], 1)
            return out / np.linalg.norm(out, axis=1, keepdims=True) if path == "rotation" else out

        place = sample("pelvis", "translation", rest["pelvis"].get("translation", (0, 0, 0)))
        world = place @ turn.T + held[:3, 3]
        turns = np.stack([sample(b, "rotation", rest[b].get("rotation", (0, 0, 0, 1))) for b in BONES], 1)
        # The hips keep the turn of what stands above them.
        up = rotation(held)
        x1, y1, z1, w1 = up
        x2, y2, z2, w2 = turns[:, 0].T
        turns[:, 0] = np.stack([w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2, w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2, w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2, w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2], 1)
        report = measure(world, turns, rest, count)
        hit = (move.hit * length - begin) / (finish - begin) if move.hit else report["hit"]
        if move.loop:
            world[:, [0, 2]] -= world[:, [0, 2]].mean(0)
        elif not move.source.startswith(("roll", "death", "hit-knock")):
            world[:, [0, 2]] -= world[0, [0, 2]]
        clips.append(f'(name:"{name}",first:{first},frames:{count},hit:{hit:.4f},stride:{report["stride"]:.3f},lead:{report["lead"]:.4f},loop:{str(move.loop).lower()})')
        print("CLIP %-14s %5.2f s  hit %.2f at %.2f s  stride %.2f m/s  hips %.2f..%.2f" % (name, (count - 1) / FPS, hit, hit * (count - 1) / FPS, report["stride"], world[:, 1].min(), world[:, 1].max()))
        row = np.concatenate([np.round(world * 8192), np.round(turns.reshape(count, -1) * 32767)], 1)
        frames.append(np.clip(row, -32767, 32767).astype("<i2"))
        first += count
    missing = set(MOVES) - {c.split('"')[1] for c in clips}
    assert not missing, missing
    write(out, b"MOVE", "(fps:%d,bones:%d,clips:[%s])" % (FPS, len(BONES), ",".join(clips)), np.concatenate(frames).tobytes())


def measure(world, turns, rest, count):
    """When the hands are fastest and how fast the ground passes under the standing foot."""
    parent = {"spine_01": "pelvis", "spine_02": "spine_01", "spine_03": "spine_02", "neck_01": "spine_03", "head": "neck_01"}
    for s in "lr":
        parent |= {f"clavicle_{s}": "spine_03", f"upperarm_{s}": f"clavicle_{s}", f"lowerarm_{s}": f"upperarm_{s}", f"hand_{s}": f"lowerarm_{s}", f"thigh_{s}": "pelvis", f"calf_{s}": f"thigh_{s}", f"foot_{s}": f"calf_{s}", f"ball_{s}": f"foot_{s}"}
    path = {b: np.empty((count, 3)) for b in BONES}
    for f in range(count):
        whole = {}
        for i, b in enumerate(BONES):
            m = matrix(turns[f, i], world[f] if b == "pelvis" else rest[b].get("translation", (0, 0, 0)))
            whole[b] = m if b == "pelvis" else whole[parent[b]] @ m
            path[b][f] = whole[b][:3, 3]
    speed = sum(np.linalg.norm(np.gradient(path[h], axis=0), axis=1) for h in ("hand_r", "hand_l")) * FPS if count > 2 else np.zeros(count)
    ground = []
    for b in ("foot_l", "foot_r", "ball_l", "ball_r"):
        y = path[b][:, 1]
        low = y < y.min() + 0.03
        d = np.diff(path[b][:, 2]) * FPS
        ground += list(d[low[1:] & low[:-1]])
    # When the left foot is farthest ahead of the right one: walks are blended step for step.
    ahead = path["foot_l"][:, 2] - path["foot_r"][:, 2]
    share = lambda frame: float(frame) / max(count - 1, 1)
    return {"hit": share(speed.argmax()), "lead": share(ahead.argmax()), "stride": abs(float(np.median(ground))) if ground else 0.0}


if __name__ == "__main__":
    {"figure": figure, "moves": moves}[sys.argv[1]](*sys.argv[2:4])
