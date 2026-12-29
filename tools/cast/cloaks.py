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
edge = round(picture.shape[0] * 0.015)
picture = cv2.resize(picture[edge:-edge, edge:-edge], (SIDE, SIDE), interpolation=cv2.INTER_AREA)
light = picture @ np.array([0.30, 0.59, 0.11], np.float32)
wide = cv2.GaussianBlur(light, (0, 0), 70)
picture = picture * (np.median(wide) / wide)[..., None] ** 0.6
light = picture @ np.array([0.30, 0.59, 0.11], np.float32)

top, low = picture.max(2), picture.min(2)
hue = cv2.cvtColor(picture, cv2.COLOR_RGB2HSV)[..., 0]
cloth = np.median(light)
glow = smooth(top, 0.55, 0.85) * smooth((top - low) / np.maximum(top, 1e-3), 0.72, 0.9) * (hue > 8) * (hue < 38)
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
print(f"{name}: threads {thread.mean():.2f} glow {glow.mean():.3f}")
