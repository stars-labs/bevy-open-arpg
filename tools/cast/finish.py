"""finish.py baked.npz out_stem size glow [dye]: sharpen, shrink and store the three pictures of a figure.

dye = LOW-HIGH:VALUE:SATURATION, for example 240-320:0.5:1.3: cloth whose hue lies between LOW and
HIGH degrees keeps its hue and gets this share of its brightness and colour.
"""

import sys

import cv2
import numpy as np

baked, stem, size, glow = np.load(sys.argv[1]), sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
colour, normal, stuff = (baked[k].astype(np.float32) / 255 for k in ("colour", "normal", "stuff"))
shrink = lambda p: cv2.resize(p, (size, size), interpolation=cv2.INTER_AREA)

shine = np.zeros(colour.shape[:2], np.float32)
if glow:
    hsv = cv2.cvtColor(colour, cv2.COLOR_RGB2HSV)
    shine = np.clip((hsv[..., 2] - 0.72) / 0.2, 0, 1) * np.clip((hsv[..., 1] - 0.42) / 0.2, 0, 1)
    shine = cv2.GaussianBlur(cv2.morphologyEx(shine, cv2.MORPH_OPEN, np.ones((3, 3))), (0, 0), 1.5)

if len(sys.argv) > 5:
    hues, value, saturation = sys.argv[5].split(":")
    low, high = map(float, hues.split("-"))
    h, s, v = cv2.split(cv2.cvtColor(colour, cv2.COLOR_RGB2HSV))
    dyed = np.clip((h - low) / 12, 0, 1) * np.clip((high - h) / 12, 0, 1) * np.clip((s - 0.10) / 0.12, 0, 1)
    v *= 1 - dyed * (1 - float(value))
    s = np.clip(s * (1 + dyed * (float(saturation) - 1)), 0, 1)
    colour = cv2.cvtColor(cv2.merge([h, s, v]), cv2.COLOR_HSV2RGB)

colour, stuff, shine = shrink(colour), shrink(stuff), shrink(shine)
# The generated metal is a haze over everything: decide, or cloth and skin glitter.
metal = np.clip((cv2.GaussianBlur(stuff[..., 2], (0, 0), 1.2) - 0.42) / 0.3, 0, 1)
stuff[..., 1] = np.clip(stuff[..., 1], 0.66 - 0.36 * metal, 1)
stuff[..., 2] = metal
soft = cv2.GaussianBlur(colour, (0, 0), 1.1)
colour = np.clip(colour + (colour - soft) * 0.55, 0, 1)
n = shrink(normal) * 2 - 1
n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-6)
shape = np.dstack([n[..., 0] * 0.5 + 0.5, n[..., 1] * 0.5 + 0.5, shine])


def store(part, picture, quality):
    bgr = (np.clip(picture[..., ::-1], 0, 1) * 255 + 0.5).astype(np.uint8)
    cv2.imwrite(f"{stem}_{part}.jpg", bgr, [cv2.IMWRITE_JPEG_QUALITY, quality, cv2.IMWRITE_JPEG_SAMPLING_FACTOR, cv2.IMWRITE_JPEG_SAMPLING_FACTOR_444])


store("c", colour, 90)
store("n", shape, 90)
store("s", stuff, 88)
print("PICTURES", stem, size, "glow", round(float(shine.mean()), 4), "metal", round(float(stuff[..., 2].mean()), 2), "rough", round(float(stuff[..., 1].mean()), 2))
