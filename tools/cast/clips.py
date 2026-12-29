"""Put the moves of the game together from the clips of the Mesh2Motion library (CC0).

A move is a list of keys (moves.py), each one a moment of a clip. Between two keys of the
same clip its own motion runs, faster or slower; between keys of different clips the body
goes over from one pose to the other. Only the turns of the bones and the way of the hips
are kept, so a move fits every figure that rig.py made.
"""

import numpy as np

from glb import BONES, Glb, above, rotation

PARENT = {"spine_01": "pelvis", "spine_02": "spine_01", "spine_03": "spine_02", "neck_01": "spine_03", "head": "neck_01"}
for s in "lr":
    PARENT |= {f"clavicle_{s}": "spine_03", f"upperarm_{s}": f"clavicle_{s}", f"lowerarm_{s}": f"upperarm_{s}", f"hand_{s}": f"lowerarm_{s}"}
    PARENT |= {f"thigh_{s}": "pelvis", f"calf_{s}": f"thigh_{s}", f"foot_{s}": f"calf_{s}", f"ball_{s}": f"foot_{s}"}
ABOVE = [BONES.index(PARENT[b]) if b in PARENT else -1 for b in BONES]
OTHER = [BONES.index(b[:-1] + {"l": "r", "r": "l"}[b[-1]]) if b.endswith(("_l", "_r")) else i for i, b in enumerate(BONES)]
EASE = {"even": lambda t: t, "in": lambda t: t * t, "out": lambda t: 1 - (1 - t) ** 2, "both": lambda t: t * t * (3 - 2 * t)}


def times(a, b):
    """One turn after the other: quaternions x, y, z, w."""
    ax, ay, az, aw = np.moveaxis(a, -1, 0)
    bx, by, bz, bw = np.moveaxis(b, -1, 0)
    return np.stack([aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz], -1)


def back(q):
    return q * np.array([-1, -1, -1, 1])


def spin(q, v):
    """A direction, turned."""
    return times(times(q, np.append(v, 0.0)), back(q))[:3]


def between(a, b, t):
    b = np.where((a * b).sum(-1, keepdims=True) < 0, -b, b)
    q = a + (b - a) * t
    return q / np.linalg.norm(q, axis=-1, keepdims=True)


def whole(turns):
    """The turns of all bones in the world."""
    out = np.empty_like(turns)
    for i, up in enumerate(ABOVE):
        out[i] = turns[i] if up < 0 else times(out[up], turns[i])
    return out


def own(turns):
    """The way back: each bone in the axes of the one above it."""
    return np.stack([turns[i] if up < 0 else times(back(turns[up]), turns[i]) for i, up in enumerate(ABOVE)])


class Library:
    """The clips that collect.py stored in one file."""

    def __init__(self, path):
        glb = Glb(path)
        nodes = [glb.nodes[glb.index[b]] for b in BONES]
        self.held = above(glb, "pelvis")
        self.turn = rotation(self.held)
        self.offsets = np.array([n.get("translation", (0, 0, 0)) for n in nodes], float)
        self.rest = np.array([n.get("rotation", (0, 0, 0, 1)) for n in nodes], float)
        self.rest[0] = times(self.turn, self.rest[0])
        self.clips = {a["name"].split("_Armature")[0]: Clip(self, glb, a) for a in glb.doc["animations"]}

    def spots(self, place, turns):
        """Where the bones are."""
        world, out = whole(turns), np.empty((len(BONES), 3))
        for i, up in enumerate(ABOVE):
            out[i] = place if up < 0 else out[up] + spin(world[up], self.offsets[i])
        return out


class Clip:
    def __init__(self, library, glb, animation):
        self.library, self.tracks, self.length = library, {}, 0.0
        for channel in animation["channels"]:
            bone, kind = glb.nodes[channel["target"]["node"]]["name"], channel["target"]["path"]
            if kind == "rotation" and bone in BONES or (bone, kind) == ("pelvis", "translation"):
                sampler = animation["samplers"][channel["sampler"]]
                at, values = glb.read(sampler["input"])[:, 0], glb.read(sampler["output"]).astype(float)
                self.length = max(self.length, float(at[-1]))
                self.tracks[bone, kind] = at, values

    def pose(self, share, mirror=False):
        """Place of the hips over the ground, from where the clip starts, and all turns."""
        library, at = self.library, share * self.length
        turns = library.rest.copy()
        for i, bone in enumerate(BONES):
            if (bone, "rotation") in self.tracks:
                when, values = self.tracks[bone, "rotation"]
                k = int(np.clip(np.searchsorted(when, at) - 1, 0, max(len(when) - 2, 0)))
                n = min(k + 1, len(when) - 1)
                t = np.clip((at - when[k]) / max(when[n] - when[k], 1e-6), 0, 1)
                turns[i] = between(values[k], values[n], t)
                if i == 0:
                    turns[i] = times(library.turn, turns[i])
        when, values = self.tracks["pelvis", "translation"]
        place = np.array([np.interp(at, when, values[:, c]) for c in range(3)])
        start = library.held[:3, :3] @ values[0]
        place = library.held[:3, :3] @ place + library.held[:3, 3] - start * (1, 0, 1)
        if mirror:
            moved = times(whole(turns), back(whole(library.rest)))[OTHER] * np.array([1, -1, -1, 1])
            turns, place = own(times(moved, whole(library.rest))), place * (-1, 1, 1)
        return place, turns


def bent(turns, bends):
    """Turns bones, and all they carry, about the axes of the world: right, up, ahead."""
    for bone, *angles in bends:
        i, world = BONES.index(bone), whole(turns)
        q = np.array([0.0, 0.0, 0.0, 1.0])
        for axis, angle in enumerate(np.radians(angles)):
            step = np.zeros(4)
            step[axis], step[3] = np.sin(angle / 2), np.cos(angle / 2)
            q = times(step, q)
        up = world[ABOVE[i]] if ABOVE[i] >= 0 else np.array([0.0, 0.0, 0.0, 1.0])
        turns = turns.copy()
        turns[i] = times(back(up), times(q, world[i]))
    return turns


def moment(library, key, share, legs):
    """The body at one moment of a clip, on the legs of another one."""
    place, turns = library.clips[key.clip].pose(share, key.mirror)
    if key.legs:
        place, stand = library.clips[key.legs[0]].pose(legs, key.mirror)
        chest = whole(turns)[1]
        lower = [i for i, b in enumerate(BONES) if b == "pelvis" or b.startswith(("thigh", "calf", "foot", "ball"))]
        turns[lower] = stand[lower]
        turns[1] = times(back(turns[0]), chest)
    return place, turns


def play(library, move, fps):
    """The frames of a move: places of the hips, turns, and the shares at which it strikes."""
    keys, at = move.keys, [0.0]
    for a, b in zip(keys, keys[1:]):
        at.append(at[-1] + (abs(b.share - a.share) * library.clips[b.clip].length if b.time is None else b.time))
    count = max(int(round(at[-1] * fps)), 1) + 1
    places, turns = np.empty((count, 3)), np.empty((count, len(BONES), 4))
    for f in range(count):
        t = f / (count - 1) * at[-1]
        k = min(int(np.searchsorted(at, t, "right")) - 1, len(keys) - 2) if len(keys) > 1 else 0
        a, b = keys[k], keys[min(k + 1, len(keys) - 1)]
        u = EASE[b.ease](np.clip((t - at[k]) / max(at[min(k + 1, len(at) - 1)] - at[k], 1e-6), 0, 1))
        same = (a.clip, a.mirror) == (b.clip, b.mirror)
        steps = a.legs and b.legs and a.legs[0] == b.legs[0]
        pose = []
        for key in (a, b):
            share = a.share + (b.share - a.share) * u if same else key.share
            legs = a.legs[1] + (b.legs[1] - a.legs[1]) * u if steps else key.legs[1] if key.legs else 0.0
            place, turn = moment(library, key, share, legs)
            pose.append((place, bent(turn, key.bend)))
        places[f] = pose[0][0] + (pose[1][0] - pose[0][0]) * u
        turns[f] = between(pose[0][1], pose[1][1], u)
        if f:
            turns[f] = np.where((turns[f] * turns[f - 1]).sum(-1, keepdims=True) < 0, -turns[f], turns[f])
    return places, turns, [second / at[-1] for second, key in zip(at, keys) if key.hit]
