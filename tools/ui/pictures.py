"""Every picture of the interface that is no atlas: the title and its depths, the portraits
of the classes, the faces of those who speak, and the two sheets of paper.

    python3 tools/ui/pictures.py title  tools/ui/paintings/title.webp <out dir>
    python3 tools/ui/pictures.py heroes tools/ui/paintings <out dir>
    python3 tools/ui/pictures.py faces  <folder painted by paint.py> <out dir>
    python3 tools/ui/pictures.py paper  <folder painted by paint.py> <out dir>
    python3 tools/ui/pictures.py places <folder painted by paint.py> <out dir>
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

# Which of the painted ones was the best.
FACES = {
    "edda": 1, "vey": 1, "watchman": 3, "captain": 2, "sutler": 2, "bound_1": 2, "bound_2": 2, "bound_3": 3,
    "malrec": 2, "vhal": 2, "vesper": 3, "nyxara": 2,
}
# name: size, painting, how much of its light is left
PAPER = {
    "leaf": ((560, 720), "vellum_1", (0.82, 0.69, 0.50)),
    "sheet": ((1100, 1140), "parchment_2", (1.75, 1.62, 1.45)),
}
PLACES = {"dawn": 1, "bastion": 1}
HEROES = ("warden", "stalker", "embercaller", "soulbinder")


def save(image, path, quality=88):
    image.save(path, "WEBP", quality=quality, method=6)
    print(f"{path.name}: {image.width}x{image.height}, {path.stat().st_size // 1024} KB")


def title(source, out):
    painting = Image.open(source).convert("RGB")
    save(painting, out / "title.webp", 90)
    # What the painting does not say itself: how near everything is, where fire burns and
    # where fog may drift. All places in pixels of the painting.
    wide, high = painting.size
    y, x = np.mgrid[0:high:2, 0:wide:2].astype(np.float32)

    def blob(cx, cy, rx, ry):
        return np.exp(-(((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2))

    ground = np.clip((y - 560) / (high - 560), 0, 1)
    near = np.full_like(x, 0.12)
    near = np.maximum(near, 0.34 * (blob(1310, 420, 560, 420) > 0.32))
    near = np.maximum(near, 0.42 * (blob(1312, 435, 260, 260) > 0.35))
    near = np.where(y > 560, np.maximum(near, 0.42 + 0.58 * ground**0.8), near)
    near = np.maximum(near, 0.64 * (blob(1082, 645, 78, 135) > 0.4))

    fire = 0.55 * blob(1312, 435, 235, 235)
    for cx, cy, r in (
        (815, 640, 70), (1467, 590, 62), (1155, 655, 26), (1199, 660, 26),
        (1308, 648, 26), (1611, 675, 30), (489, 740, 34),
    ):
        fire = np.maximum(fire, blob(cx, cy, r, r * 1.15))

    fog = 0.95 * np.clip((y - 500) / 130, 0, 1) * np.clip((high + 120 - y) / 380, 0, 1)
    fog = np.maximum(fog, 0.30 * np.clip(1 - y / 500, 0, 1))
    fog *= 1 - 0.75 * blob(1082, 640, 90, 150)
    fog *= 1 - 0.55 * blob(1312, 435, 220, 220)

    def soft(field, by):
        picture = Image.fromarray((np.clip(field, 0, 1) * 255).astype(np.uint8))
        return picture.filter(ImageFilter.GaussianBlur(by))

    depth = Image.merge("RGB", (soft(near, 9), soft(fire, 3), soft(fog, 6)))
    save(depth, out / "title_depth.webp", 92)


def places(source, out):
    """The morning behind the last words, and what one sees on the way into the second
    chapter; their depths follow from the pictures themselves."""
    for name, seed in PLACES.items():
        path = source / f"{name}_{seed}.png"
        if not path.exists():
            continue
        painting = Image.open(path).convert("RGB")
        save(painting, out / f"{name}.webp", 88)
        a = np.asarray(painting, np.float32)[::2, ::2] / 255
        y = np.mgrid[0 : a.shape[0], 0 : a.shape[1]][0] / a.shape[0]
        near = 0.15 + 0.85 * np.clip((y - 0.55) / 0.45, 0, 1) ** 0.9
        fire = np.clip((a[..., 0] - a[..., 2] - 0.16) * 2.6, 0, 1) * np.clip(a.max(-1) * 1.7 - 0.45, 0, 1)
        fog = 0.85 * np.clip((y - 0.42) / 0.16, 0, 1) * np.clip((1.12 - y) / 0.4, 0, 1)

        def soft(field, by):
            picture = Image.fromarray((np.clip(field, 0, 1) * 255).astype(np.uint8))
            return picture.filter(ImageFilter.GaussianBlur(by))

        save(Image.merge("RGB", (soft(near, 9), soft(fire, 5), soft(fog, 8))), out / f"{name}_depth.webp", 92)


def heroes(source, out):
    for name in HEROES:
        found = sorted(p for p in source.iterdir() if name in p.stem)
        picture = Image.open(found[0]).convert("RGB")
        wide = min(picture.width, picture.height * 2 // 3)
        high = wide * 3 // 2
        left, top = (picture.width - wide) // 2, 0
        picture = picture.crop((left, top, left + wide, top + high))
        save(picture.resize((400, 600), Image.LANCZOS), out / f"hero_{name}.webp", 86)


def faces(source, out):
    wide, high = 220, 284
    y, x = np.mgrid[0:high, 0:wide].astype(np.float32)
    # A soft edge: they come out of the dark, no box holds them.
    edge = np.minimum(np.minimum(x, wide - 1 - x) / 26, np.minimum(y / 22, (high - 1 - y) / 60))
    mask = Image.fromarray((np.clip(edge, 0, 1) ** 1.2 * 255).astype(np.uint8))
    for name, seed in FACES.items():
        picture = Image.open(source / f"{name}_{seed}.png").convert("RGB")
        crop = min(picture.width, picture.height * wide // high)
        tall = crop * high // wide
        left = (picture.width - crop) // 2
        picture = picture.crop((left, 0, left + crop, tall)).resize((wide, high), Image.LANCZOS)
        picture.putalpha(mask)
        save(picture, out / f"face_{name}.webp", 86)


def paper(source, out):
    rng = np.random.default_rng(7)
    for name, ((wide, high), painting, light) in PAPER.items():
        picture = Image.open(source / f"{painting}.png").convert("RGB")
        # Its own edge lies on white: only the middle is of use.
        rim = picture.width // 22
        picture = picture.crop((rim, rim, picture.width - rim, picture.height - rim))
        scale = max(wide / picture.width, high / picture.height)
        size = (round(picture.width * scale), round(picture.height * scale))
        picture = picture.resize(size, Image.LANCZOS)
        left, top = (size[0] - wide) // 2, (size[1] - high) // 2
        picture = picture.crop((left, top, left + wide, top + high))
        # A worn edge: rough where hands have held it.
        rough = np.zeros((high, wide), np.float32)
        for cells, power in ((9, 9.0), (28, 5.0), (90, 2.5)):
            field = Image.fromarray((rng.random((cells, cells)) * 255).astype(np.uint8))
            field = field.resize((wide, high), Image.BICUBIC)
            rough += (np.asarray(field, np.float32) / 255 - 0.5) * 2 * power
        y, x = np.mgrid[0:high, 0:wide].astype(np.float32)
        away = np.minimum(np.minimum(x, wide - 1 - x), np.minimum(y, high - 1 - y)) + rough - 11
        mask = Image.fromarray((np.clip(away / 1.6, 0, 1) * 255).astype(np.uint8))
        dark = np.clip(away / 46, 0, 1)[..., None] ** 0.6
        burnt = np.asarray(picture, np.float32) * light * (0.42 + 0.58 * dark)
        picture = Image.fromarray(np.clip(burnt, 0, 255).astype(np.uint8))
        picture.putalpha(mask)
        save(picture, out / f"{name}.webp", 84)


if __name__ == "__main__":
    kind, source, out = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    out.mkdir(parents=True, exist_ok=True)
    {"title": title, "heroes": heroes, "faces": faces, "paper": paper, "places": places}[kind](source, out)
