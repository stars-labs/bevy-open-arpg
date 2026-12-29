#!/usr/bin/env python3
"""Build the ground and masonry surfaces of the world from Poly Haven scans (CC0).

    python3 tools/textures/surfaces.py <cache dir> <out dir> [name ...]

Every surface becomes two pictures in <out dir>, 1024 px square and seamless:

    <name>_a.jpg   colour, graded to the game's palette, cavities darkened
    <name>_n.jpg   normal x, normal y (OpenGL), height

The runtime stacks them into two texture arrays (`src/world/surface.rs`); the
order there is the order of `SURFACES` here. Sheets for review: <out dir>/sheet.jpg.
Needs numpy and opencv.
"""

import json
import subprocess
import sys
from pathlib import Path

import cv2
import numpy as np

SIZE = 1024
AGENT = "asset-fetch/1.0"

# name: (Poly Haven asset, mean colour as sRGB 0..1, share of the target tint, saturation, contrast, normal strength)
SURFACES = {
    "ash": ("burned_ground_01", (0.215, 0.205, 0.205), 0.55, 0.55, 1.05, 1.0),
    "dirt": ("rocky_trail", (0.330, 0.300, 0.275), 0.60, 0.60, 1.10, 1.0),
    "flags": ("stone_pathway_02", (0.300, 0.300, 0.310), 0.65, 0.50, 1.10, 1.0),
    "crazed": ("monastery_stone_floor", (0.310, 0.305, 0.315), 0.65, 0.55, 1.10, 1.0),
    "cobbles": ("cobblestone_floor_08", (0.325, 0.320, 0.325), 0.60, 0.45, 1.15, 1.0),
    "rubble": ("rocks_ground_01", (0.330, 0.320, 0.315), 0.60, 0.45, 1.05, 1.0),
    "mud": ("brown_mud", (0.225, 0.215, 0.205), 0.60, 0.60, 1.05, 1.0),
    "moss": ("coast_sand_rocks_02", (0.235, 0.255, 0.200), 0.45, 0.60, 1.05, 1.0),
    "cliff": ("rock_face_04", (0.265, 0.262, 0.270), 0.70, 0.45, 1.10, 1.0),
    "ashlar": ("rock_2", (0.390, 0.385, 0.385), 0.80, 0.40, 0.90, 0.9),
    "masonry": ("rock_wall_08", (0.330, 0.330, 0.340), 0.55, 0.50, 1.15, 1.0),
    "planks": ("weathered_brown_planks", (0.270, 0.235, 0.205), 0.55, 0.65, 1.10, 1.0),
    "slates": ("roof_slates_02", (0.260, 0.265, 0.285), 0.70, 0.40, 1.10, 1.0),
    "iron": ("rusty_metal_04", (0.250, 0.235, 0.225), 0.60, 0.55, 1.10, 0.8),
    "bark": ("pine_bark", (0.220, 0.200, 0.185), 0.70, 0.40, 1.10, 1.0),
    "straw": ("withered_grass", (0.300, 0.275, 0.215), 0.55, 0.60, 1.05, 1.0),
}


def fetch(url, path):
    if not path.exists() or path.stat().st_size == 0:
        subprocess.run(["curl", "-sf", "--retry", "5", "--retry-all-errors", "-m", "300", "-A", AGENT, url, "-o", str(path)], check=True)
    return path


def scan(cache, asset, resolution="2k"):
    listing = json.loads(fetch(f"https://api.polyhaven.com/files/{asset}", cache / f"{asset}.json").read_text())
    maps = {}
    for key, names in {
        "colour": ("Diffuse",),
        "normal": ("nor_gl",),
        "height": ("Displacement",),
        "ao": ("AO",),
    }.items():
        for name in names:
            if name in listing and resolution in listing[name]:
                kinds = listing[name][resolution]
                kind = "jpg" if "jpg" in kinds else "png"
                path = fetch(kinds[kind]["url"], cache / f"{asset}_{key}.{kind}")
                maps[key] = cv2.imread(str(path), cv2.IMREAD_COLOR)[:, :, ::-1].astype(np.float32) / 255.0
    return maps


def wrapped(image, border, operation):
    """Run a filter on a tile as if it repeated."""
    padded = cv2.copyMakeBorder(image, border, border, border, border, cv2.BORDER_WRAP)
    return operation(padded)[border:-border, border:-border]


def resize(image):
    return cv2.resize(image, (SIZE, SIZE), interpolation=cv2.INTER_AREA)


def luminance(rgb):
    return rgb @ np.array([0.2126, 0.7152, 0.0722], np.float32)


def grade(colour, ao, height, target, share, saturation, contrast):
    # Broad strokes: noise below a few pixels only shimmers at the distance of the camera.
    smooth = wrapped(colour, 24, lambda c: cv2.bilateralFilter(c, 9, 0.12, 5.0))
    colour = smooth + (colour - smooth) * 0.45
    # Level large blotches so that the tile does not show when it repeats.
    grey = luminance(colour)
    blotches = wrapped(grey, 256, lambda g: cv2.GaussianBlur(g, (0, 0), 110))
    colour = colour * (blotches.mean() / np.maximum(blotches, 1e-3))[:, :, None] ** 0.8
    grey = luminance(colour)[:, :, None]
    colour = grey + (colour - grey) * saturation
    mean = colour.reshape(-1, 3).mean(0)
    colour = mean + (colour - mean) * contrast
    # Pull the mean to the palette, keep part of the material's own hue.
    target = np.array(target, np.float32)
    own = mean * (luminance(target) / luminance(mean))
    colour = colour * ((own * (1 - share) + target * share) / np.maximum(mean, 1e-3))
    cavity = np.clip(0.55 + 0.45 * ao, 0, 1) * np.clip(0.80 + 0.35 * height, 0, 1.08)
    colour = colour * cavity[:, :, None]
    return np.clip(colour * (luminance(target) / luminance(colour).mean()), 0, 1)


def build(cache, out, name):
    asset, target, share, saturation, contrast, strength = SURFACES[name]
    maps = {key: resize(value) for key, value in scan(cache, asset).items()}
    height = maps["height"][:, :, 0]
    low, high = np.percentile(height, [1, 99])
    height = np.clip((height - low) / max(high - low, 1e-4), 0, 1)
    ao = maps["ao"][:, :, 0] if "ao" in maps else np.ones_like(height)
    colour = grade(maps["colour"], ao, height, target, share, saturation, contrast)
    normal = wrapped(maps["normal"], 8, lambda n: cv2.GaussianBlur(n, (0, 0), 0.8))
    xy = np.clip((normal[:, :, :2] - 0.5) * strength + 0.5, 0, 1)
    packed = np.dstack([xy, wrapped(height, 8, lambda h: cv2.GaussianBlur(h, (0, 0), 0.8))])
    save = lambda path, rgb, q: cv2.imwrite(
        str(path),
        (np.clip(rgb, 0, 1)[:, :, ::-1] * 255 + 0.5).astype(np.uint8),
        [cv2.IMWRITE_JPEG_QUALITY, q, cv2.IMWRITE_JPEG_SAMPLING_FACTOR, cv2.IMWRITE_JPEG_SAMPLING_FACTOR_444],
    )
    save(out / f"{name}_a.jpg", colour, 86)
    save(out / f"{name}_n.jpg", packed, 86)
    return colour, packed


def main():
    cache, out = Path(sys.argv[1]), Path(sys.argv[2])
    cache.mkdir(parents=True, exist_ok=True)
    out.mkdir(parents=True, exist_ok=True)
    cells = []
    for name in sys.argv[3:] or SURFACES:
        colour, packed = build(cache, out, name)
        # Two tiles side by side show seams; the right third shows the packed map.
        tile = cv2.resize(np.tile(colour, (2, 2, 1)), (384, 384), interpolation=cv2.INTER_AREA)
        cell = np.hstack([tile, cv2.resize(packed, (384, 384), interpolation=cv2.INTER_AREA)])
        cell = (np.clip(cell, 0, 1)[:, :, ::-1] * 255).astype(np.uint8).copy()
        cv2.putText(cell, name, (8, 24), cv2.FONT_HERSHEY_SIMPLEX, 0.8, (255, 255, 255), 2)
        cells.append(cell)
        print(name, "mean", np.round(colour.reshape(-1, 3).mean(0), 3), flush=True)
    while len(cells) % 3:
        cells.append(np.zeros_like(cells[0]))
    rows = [np.hstack(cells[i : i + 3]) for i in range(0, len(cells), 3)]
    cv2.imwrite(str(out / "sheet.jpg"), np.vstack(rows), [cv2.IMWRITE_JPEG_QUALITY, 82])


if __name__ == "__main__":
    main()
