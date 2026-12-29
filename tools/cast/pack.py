"""Store figures and moves in the two small formats the game reads.

    python3 tools/cast/pack.py figure name.glb name.fig
    python3 tools/cast/pack.py moves <collected.glb> moves.bin

`collected.glb` comes from collect.py. Both formats start with four letters, the length of a
RON header, and the header. Then follow

    figure  per vertex: position 3 x f32, normal 3 x i8 + 0, layout 2 x u16, joints 4 x u8,
            weights 4 x u8; then the triangles as 3 x u16
    moves   per frame: place of the hips 3 x i16 (1/8192 m), then one rotation per bone
            4 x i16
"""

import struct
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
from glb import BONES, Glb, rotation  # noqa: E402

FPS = 30


def write(path, magic, header, *parts):
    text = header.encode()
    Path(path).write_bytes(magic + struct.pack("<I", len(text)) + text + b"".join(parts))
    print("STORED", path, Path(path).stat().st_size)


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
    from clips import Library, play
    from moves import MOVES

    library = Library(source)
    clips, frames, first = [], [], 0
    for name, move in MOVES.items():
        world, turns, hits = play(library, move, FPS)
        count = len(world)
        if move.loop:
            world[:, [0, 2]] -= world[:, [0, 2]].mean(0)
        stride, lead = steps(np.stack([library.spots(*frame) for frame in zip(world, turns)]), count)
        clips.append(f'(name:"{name}",first:{first},frames:{count},hits:[{",".join(f"{hit:.4f}" for hit in hits)}],stride:{stride:.3f},lead:{lead:.4f},loop:{str(move.loop).lower()})')
        print("MOVE %-14s %5.2f s  hits %-20s stride %.2f m/s  hips %.2f..%.2f" % (name, (count - 1) / FPS, " ".join("%.2f" % (hit * (count - 1) / FPS) for hit in hits), stride, world[:, 1].min(), world[:, 1].max()))
        row = np.concatenate([np.round(world * 8192), np.round(turns.reshape(count, -1) * 32767)], 1)
        frames.append(np.clip(row, -32767, 32767).astype("<i2"))
        first += count
    write(out, b"MOVE", "(fps:%d,bones:%d,clips:[%s])" % (FPS, len(BONES), ",".join(clips)), np.concatenate(frames).tobytes())


def steps(spots, count):
    """How fast the ground passes under the standing foot, and when the left one is farthest ahead: walks are blended step for step."""
    left, right = spots[:, BONES.index("foot_l")], spots[:, BONES.index("foot_r")]
    ground = []
    for bone in ("foot_l", "foot_r", "ball_l", "ball_r"):
        y, z = spots[:, BONES.index(bone), 1], spots[:, BONES.index(bone), 2]
        low = y < y.min() + 0.03
        ground += list((np.diff(z) * FPS)[low[1:] & low[:-1]])
    return abs(float(np.median(ground))) if ground else 0.0, float((left - right)[:, 2].argmax()) / max(count - 1, 1)


if __name__ == "__main__":
    {"figure": figure, "moves": moves}[sys.argv[1]](*sys.argv[2:4])
