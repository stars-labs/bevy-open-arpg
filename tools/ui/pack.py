#!/usr/bin/env python3
"""Puts pictures of the interface into one and writes where they lie.

    python3 tools/ui/pack.py frames <folder with png and json of frames.py> <out dir>

Writes `frames.webp` and `ui_frames.ron`. Every frame gets a soft shadow, so that it stands
off the world; the straight parts of a border are made to repeat. Needs numpy, scipy, pillow.
"""

import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

SCALE = 2  # pixels of the picture for one of the design
PAD = 10  # pixels of the design around a piece, for its shadow
GAP = 8  # pixels between two pieces
WIDE = 2560  # pixels of the whole picture from side to side
RIM = 100  # pixels from the edge of the panel to its hollow, between the corners; ui_frame.wgsl knows it too


def spread(rgba, steps=24):
    """Lets the colours run out under what is transparent, so that no dark or light edge appears when the picture is made smaller."""
    a = rgba[..., 3]
    solid = a > 0.02
    if solid.all() or not solid.any():
        return rgba
    near = ndimage.distance_transform_edt(~solid, return_distances=False, return_indices=True)
    out = rgba.copy()
    out[..., :3] = rgba[..., :3][tuple(near)]
    return out


def shadowed(rgba, dark=0.72, soft=9.0, down=5):
    """The piece over its own soft shadow."""
    a = rgba[..., 3]
    s = ndimage.gaussian_filter(a, soft)
    s = np.maximum(ndimage.shift(s, (down, 0), order=1), ndimage.gaussian_filter(a, soft / 3))
    s = np.clip(s * 1.25, 0, 1) * dark
    both = a + s * (1 - a)
    out = np.zeros_like(rgba)
    out[..., 3] = both
    out[..., :3] = rgba[..., :3] * (a / np.maximum(both, 1e-4))[..., None]
    return out


def repeating(rgba, start, end, axis, blend=6):
    """The part between start and end can be laid end to end."""
    p = np.moveaxis(rgba, axis, 0).copy()
    for i in range(blend):
        w = (i + 0.5) / blend
        p[end - blend + i] = p[end - blend + i] * (1 - w) + p[start - blend + i] * w
    return np.moveaxis(p, 0, axis)


class Sheet:
    """Places rectangles, each as high up as it fits."""

    def __init__(self, wide, high):
        self.free, self.low = [(0, 0, wide, high)], 0

    def put(self, w, h):
        fits = [(fy + h, fx) for fx, fy, fw, fh in self.free if fw >= w and fh >= h]
        if not fits:
            raise SystemExit("the sheet is too small")
        y, x = min(fits)
        y -= h
        self.take(x, y, w, h)
        self.low = max(self.low, y + h)
        return x, y

    def take(self, x, y, w, h):
        left = []
        for fx, fy, fw, fh in self.free:
            if x >= fx + fw or x + w <= fx or y >= fy + fh or y + h <= fy:
                left.append((fx, fy, fw, fh))
                continue
            for r in ((fx, fy, x - fx, fh), (x + w, fy, fx + fw - x - w, fh), (fx, fy, fw, y - fy), (fx, y + h, fw, fy + fh - y - h)):
                if r[2] > 0 and r[3] > 0:
                    left.append(r)
        self.free = [a for i, a in enumerate(left) if not any(i != j and b[0] <= a[0] and b[1] <= a[1] and b[0] + b[2] >= a[0] + a[2] and b[1] + b[3] >= a[1] + a[3] and (a != b or j < i) for j, b in enumerate(left))]


def ron(value):
    if isinstance(value, dict):
        return "{" + ", ".join(f'"{k}": {ron(v)}' for k, v in value.items()) + "}"
    if isinstance(value, (list, tuple)):
        return "(" + ", ".join(ron(v) for v in value) + ")"
    return repr(round(float(value), 2))


def frames(source, out):
    pieces = {}
    for path in sorted(source.glob("*.json")):
        info = json.loads(path.read_text())
        rgba = np.asarray(Image.open(path.with_suffix(".png")).convert("RGBA")).astype(np.float32) / 255
        w, h = info["size"]
        pad = PAD if info["shadow"] else 2
        rgba = np.pad(rgba, ((pad * SCALE, pad * SCALE), (pad * SCALE, pad * SCALE), (0, 0)))
        spots = {k: (v[0], h - v[1], *v[2:]) for k, v in info["spots"].items()}  # from the upper left corner
        if path.stem == "bar":
            # What reaches over the glass is drawn once more above the liquid.
            y, x = np.mgrid[0 : rgba.shape[0], 0 : rgba.shape[1]] / SCALE - pad + 0.25
            for name in ("life", "power"):
                cx, cy, r = spots[name]
                over = rgba.copy()
                over[..., 3] *= np.clip(r + 0.5 - np.hypot(x - cx, y - cy), 0, 1)
                half = int(r) + 2
                x0, y0 = int(cx - half + pad) * SCALE, int(cy - half + pad) * SCALE
                pieces[f"over_{name}"] = dict(rgba=over[y0 : y0 + 4 * half, x0 : x0 + 4 * half], size=(2 * half, 2 * half), pad=0, cut=(0, 0, 0, 0), spots={})
        if path.stem == "over_great":
            y, x = np.mgrid[0 : rgba.shape[0], 0 : rgba.shape[1]] / SCALE - pad + 0.25
            rgba[..., 3] *= np.clip(40.5 - np.hypot(x - w / 2, y - h / 2), 0, 1)
        if info["shadow"]:
            rgba = shadowed(rgba)
        cut = info["cut"] or (0, 0, 0, 0)
        if cut[0]:
            rgba = repeating(rgba, (cut[0] + pad) * SCALE, (w - cut[2] + pad) * SCALE, 1)
        if cut[1]:
            rgba = repeating(rgba, (cut[1] + pad) * SCALE, (h - cut[3] + pad) * SCALE, 0)
        pieces[path.stem] = dict(rgba=rgba, size=(w, h), pad=pad, cut=cut, spots=spots)
    sheet = Sheet(WIDE, 4096)
    picture = np.zeros((4096, WIDE, 4), np.float32)
    table = {}
    for name, p in sorted(pieces.items(), key=lambda kv: -max(kv[1]["rgba"].shape[:2])):
        h, w = p["rgba"].shape[:2]
        x, y = sheet.put(w + GAP, h + GAP)
        area = picture[y : y + h, x : x + w]
        area[:] = np.where(p["rgba"][..., 3:] > 0, p["rgba"], area)
        table[name] = dict(rect=(x, y, w, h), size=p["size"], pad=p["pad"], cut=p["cut"], hollow=0, spots=p["spots"])
        if name == "panel":
            # The middle of the border, without the spandrels in its corners, holds other
            # pieces; ui_frame.wgsl leaves it out.
            q = (p["pad"] + 120) * SCALE
            sheet.free += [(x + q, y + RIM, w - 2 * q, h - 2 * RIM), (x + RIM, y + q, w - 2 * RIM, h - 2 * q)]
            table[name]["hollow"] = q
    picture = spread(picture[: (sheet.low + 7) // 8 * 8])
    Image.fromarray((np.clip(picture, 0, 1) * 255 + 0.5).astype(np.uint8)).save(out / "frames.webp", quality=94, alpha_quality=100, method=6, exact=True)
    lines = ["// Where the frames lie in assets/images/ui/frames.webp. Written by tools/ui/pack.py.", "{"]
    for name, t in sorted(table.items()):
        lines.append(f'    "{name}": (rect: {ron(t["rect"])}, size: {ron(t["size"])}, pad: {ron(t["pad"])}, cut: {ron(t["cut"])}, hollow: {ron(t["hollow"])}, spots: {ron(t["spots"])}),')
    (out / "ui_frames.ron").write_text("\n".join([*lines, "}", ""]))
    print(f"frames.webp: {picture.shape[1]} x {picture.shape[0]}, {len(table)} pieces, {(out / 'frames.webp').stat().st_size // 1024} KB")


if __name__ == "__main__":
    kind, source, out = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    out.mkdir(parents=True, exist_ok=True)
    {"frames": frames}[kind](source, out)
