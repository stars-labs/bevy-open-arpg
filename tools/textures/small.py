#!/usr/bin/env python3
"""The pictures of figures and surfaces for the web, which draws none with a side above 512 px.

    python3 tools/textures/small.py [name ...]

Halves every JPEG picture of assets/figures and assets/textures that is larger, in the light it
shows, and writes it to the same path below assets/small. `scripts/build_web.sh` puts these in
the place of the large ones: the page loads a third of the bytes and has nothing to shrink.
Run it for the names whose large picture has changed; a test of `src/pictures.rs` compares them.
Needs numpy and opencv.
"""

import sys
from pathlib import Path

import cv2
import numpy as np

ASSETS = Path(__file__).resolve().parents[2] / "assets"
MOST = 512
# Colours are averaged as light, everything else as the numbers it is.
COLOURS = ("_c", "_a")


def light(value):
    return np.where(value <= 0.04045, value / 12.92, ((value + 0.055) / 1.055) ** 2.4)


def screen(value):
    return np.where(value <= 0.0031308, value * 12.92, 1.055 * value ** (1 / 2.4) - 0.055)


def halved(picture, colour):
    picture = picture.astype(np.float64) / 255
    picture = light(picture) if colour else picture
    while picture.shape[0] > MOST:
        rows, columns = picture.shape[0] // 2, picture.shape[1] // 2
        picture = picture.reshape(rows, 2, columns, 2, 3).mean((1, 3))
    picture = screen(picture) if colour else picture
    return (picture * 255 + 0.5).astype(np.uint8)


def main():
    names = sys.argv[1:]
    for large in sorted([*ASSETS.glob("figures/*.jpg"), *ASSETS.glob("textures/**/*.jpg")]):
        if names and large.stem.rsplit("_", 1)[0] not in names:
            continue
        picture = cv2.imread(str(large), cv2.IMREAD_COLOR)
        small = ASSETS / "small" / large.relative_to(ASSETS)
        if picture.shape[0] <= MOST:
            small.unlink(missing_ok=True)
            continue
        small.parent.mkdir(parents=True, exist_ok=True)
        options = [cv2.IMWRITE_JPEG_QUALITY, 86, cv2.IMWRITE_JPEG_SAMPLING_FACTOR, cv2.IMWRITE_JPEG_SAMPLING_FACTOR_444]
        cv2.imwrite(str(small), halved(picture, large.stem.endswith(COLOURS)), options)


if __name__ == "__main__":
    main()
