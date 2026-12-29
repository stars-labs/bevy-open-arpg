#!/usr/bin/env python3
"""The three pictures of a cloak from one flat picture of its cloth.

    python3 tools/cast/cloaks.py <cloth.png> <out dir> <name>

Writes <name>_c.jpg (colour), <name>_n.jpg (relief of the weave and the embroidery, glow
in blue) and <name>_s.jpg (openness, roughness, metal of the threads). How the cloak is
cut stands in assets/figures/<name>.cloak.
"""

import sys

import cv2
import numpy as np

SIDE = 512
source, out, name = sys.argv[1:4]


def smooth(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


picture = cv2.imread(source, cv2.IMREAD_COLOR)[..., ::-1].astype(np.float32) / 255


def cloth_within(share):
    """From where to where the rows (or columns) hold cloth and not the white paper."""
    middle = len(share) // 2
    paper = np.flatnonzero(share > 0.25)
    first = max([i for i in paper if i < middle], default=0)
    last = min([i for i in paper if i > middle], default=len(share))
    inset = len(share) // 70
    return slice(first + inset, last - inset)


paper = (picture.min(2) > 0.72) & (picture.max(2) - picture.min(2) < 0.08)
picture = picture[cloth_within(paper.mean(1)), cloth_within(paper.mean(0))]
picture = cv2.resize(picture, (SIDE, SIDE), interpolation=cv2.INTER_AREA)
# Both edges of the cloth are the left one of the picture.
aside = smooth(np.arange(SIDE, dtype=np.float32) / SIDE, 0.70, 0.76)[None, :, None]
picture = picture * (1 - aside) + picture[:, ::-1] * aside
# Worn, the cloth is half as wide at the shoulders as at the hem: the sign in the middle
# lies flat in the picture and stands upright on the back.
rows = np.arange(SIDE, dtype=np.float32) / SIDE
dense = cv2.GaussianBlur(np.where((rows > 0.27) & (rows < 0.52), 2.1, 0.62).astype(np.float32), (0, 0), SIDE / 28)
from_row = np.cumsum(dense) / dense.sum() * (SIDE - 1)
picture = cv2.remap(picture, *np.meshgrid(np.arange(SIDE, dtype=np.float32), from_row.astype(np.float32).ravel()), cv2.INTER_LINEAR)
light = picture @ np.array([0.30, 0.59, 0.11], np.float32)
wide = cv2.GaussianBlur(light, (0, 0), 70)
picture = picture * (np.median(wide) / wide)[..., None] ** 0.6
light = picture @ np.array([0.30, 0.59, 0.11], np.float32)

top, low = picture.max(2), picture.min(2)
hue = cv2.cvtColor(picture, cv2.COLOR_RGB2HSV)[..., 0]
cloth = np.median(light)
rich = (top - low) / np.maximum(top, 1e-3)
# Embers: orange at the edges, almost white in the middle; gold thread is neither.
embers = smooth(top, 0.35, 0.60) * smooth(rich, 0.70, 0.84) * (hue < 34) + smooth(top, 0.80, 0.92) * smooth(rich, 0.18, 0.28)
glow = np.clip(cv2.GaussianBlur(embers * (hue > 8) * (hue < 50), (0, 0), 0.9) * 1.8, 0, 1)
thread = smooth(cv2.GaussianBlur(light, (0, 0), 0.8), cloth + 0.07, cloth + 0.22) * (1 - glow)

height = cv2.GaussianBlur(light, (0, 0), 0.7) * 1.2 + cv2.GaussianBlur(thread, (0, 0), 1.2) * 1.6
slope = [cv2.Sobel(height, cv2.CV_32F, dx, 1 - dx, ksize=3) * 0.55 for dx in (1, 0)]
fit = 1 / np.sqrt(1 + slope[0] ** 2 + slope[1] ** 2)
relief = np.stack([-slope[0] * fit * 0.5 + 0.5, slope[1] * fit * 0.5 + 0.5, glow], 2)
hollow = np.clip((cv2.GaussianBlur(height, (0, 0), 4) - height) * 1.4, 0, 0.5)
stuff = np.stack([1 - hollow, 0.88 - 0.36 * thread, 0.75 * thread], 2)

for part, image in (("c", picture), ("n", relief), ("s", stuff)):
    data = np.round(np.clip(image, 0, 1) * 255).astype(np.uint8)[..., ::-1]
    cv2.imwrite(f"{out}/{name}_{part}.jpg", data, [cv2.IMWRITE_JPEG_QUALITY, 90])
print(f"{name}: threads {thread.mean():.2f} glow {glow.mean():.4f}")
