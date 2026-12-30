"""The drawn forms of the kit in one file, laid out as the graphics card takes them: the game only has to copy.

    kit.forms   u32: how many pieces, in the order of kit.ron; two u32 for each: corners and indices
                then for each piece one after the other
                  its places       3 x f32
                  its directions   4 x i8, the last one empty
                  its texture      2 x f16
                  its surfaces     2 x f16: kind and seed
                  its colours      4 x u8: tint, and how much of the sky it sees
                  its indices      u16, filled up to four bytes

`src/world/forms.rs` reads it.
"""
import numpy as np


def write_forms(path, pieces):
    """Each piece: places, directions, texture, surfaces, colours of 0 to 1, triangles."""
    head, blob = [len(pieces)], bytearray()
    for p, nrm, uv, mat, colour, f in pieces:
        assert len(p) <= 65536, "indices have two bytes"
        head += [len(p), f.size]
        blob += p.astype("<f4").tobytes()
        blob += np.column_stack([np.round(nrm * 127), np.zeros(len(p))]).astype("<i1").tobytes()
        blob += (np.round(uv * 256) / 256).astype("<f2").tobytes()
        blob += (np.round(mat * 256) / 256).astype("<f2").tobytes()
        blob += (colour * 255 + 0.5).astype("<u1").tobytes()
        blob += f.astype("<u2").tobytes()
        blob += bytes(-len(blob) % 4)
    path.write_bytes(np.array(head, "<u4").tobytes() + bytes(blob))
