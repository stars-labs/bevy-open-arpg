"""Puts the icons of the interface into three pictures and writes down where each lies.

    python3 tools/ui/icons.py <out dir> [things folder]

skills.webp   the paintings in tools/ui/skills, all cut to the same size; the ring they lie in
              and its shadow are drawn by assets/shaders/ui_icon.wgsl
things.webp   what tools/ui/things.py has rendered, with the light that falls out of it;
              without that folder it stays as it is
signs.webp    the glyphs in tools/ui/signs (white on black) and some drawn here, carved: they
              get a lit upper left edge and are tinted by the game
ui_icons.ron  their names in order, for assets/data
"""

import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as nd

HERE = Path(__file__).parent
SKILL, THING, SIGN = 192, 176, 96
COLUMNS = {"skills": 8, "things": 8, "signs": 16}

# The first strike of a class, then its skills by level.
SKILLS = """
warden_basic rupture dash nova sunder leap roar verdict
stalker_basic soulpiercer vault rain burst lunge fan storm
embercaller_basic cinderfall ashstep frostring ashlance ward flamefan comet
soulbinder_basic covenant recall volley sacrifice exchange bulwark choir
""".split()


def sheet(cells, columns, side):
    rows = -(-len(cells) // columns)
    out = np.zeros((rows * side, columns * side, 4), np.uint8)
    for i, cell in enumerate(cells):
        y, x = divmod(i, columns)
        out[y * side : (y + 1) * side, x * side : (x + 1) * side] = cell
    return Image.fromarray(out)


def skill(name):
    im = Image.open(HERE / "skills" / f"{name}.webp").convert("RGB")
    side = min(im.size)
    left, top = (im.width - side) // 2, (im.height - side) // 2
    im = im.crop((left, top, left + side, top + side)).resize((SKILL, SKILL), Image.LANCZOS)
    a = np.asarray(im, float) / 255
    # The same depth in all of them: the darkest is dark, the brightest shines.
    grey = a @ (0.30, 0.55, 0.15)
    lo, hi = np.percentile(grey, (2, 99.3))
    a = np.clip((a - lo * 0.8) / max(hi - lo * 0.8, 0.2), 0, 1) ** 0.96
    return np.dstack([a * 255 + 0.5, np.full(grey.shape, 255)]).astype(np.uint8)


def thing(path):
    a = np.asarray(Image.open(path).convert("RGBA").resize((THING, THING), Image.LANCZOS), float) / 255
    rgb, solid = a[..., :3], a[..., 3]
    # What glows lights the air around it.
    bright = np.clip((rgb.max(-1) - 0.72) * 3.4, 0, 1) * np.clip((rgb.max(-1) - rgb.min(-1) - 0.35) * 3, 0, 1) * solid
    halo = sum(nd.gaussian_filter(bright, s) * k for s, k in ((3, 0.55), (8, 0.8)))
    tone = np.dstack([nd.gaussian_filter(rgb[..., c] * bright, 8) for c in range(3)]) / (nd.gaussian_filter(bright, 8)[..., None] + 1e-4)
    halo = np.clip(halo, 0, 0.75) * (1 - solid)
    # A thin shadow parts it from the glass.
    shade = np.clip(nd.gaussian_filter(solid, 2.4) * 0.9, 0, 1) * (1 - solid)
    both = solid + (1 - solid) * np.maximum(halo, shade)
    out = rgb * solid[..., None] + tone * halo[..., None]
    out = out / np.maximum(both, 1e-4)[..., None]
    # What runs out of the picture fades.
    y, x = np.mgrid[0:THING, 0:THING] + 0.5
    edge = np.clip(np.minimum.reduce([x, y, THING - x, THING - y]) / 7, 0, 1)
    return (np.dstack([np.clip(out, 0, 1), both * edge]) * 255 + 0.5).astype(np.uint8)


def carve(glyph):
    """A white glyph on black becomes a sign of cast metal in neutral tones."""
    big = SIGN * 4
    a = np.asarray(glyph.convert("L"), float) / 255
    lo, hi = np.percentile(a, 20), np.percentile(a, 99.5)
    a = np.clip((a - lo) / max(hi - lo, 0.1), 0, 1)
    solid = a > 0.5
    # Specks are no part of it.
    parts, count = nd.label(solid)
    if count:
        sizes = nd.sum(solid, parts, range(1, count + 1))
        solid = np.isin(parts, 1 + np.flatnonzero(sizes > max(sizes.max() * 0.004, 12)))
    a = np.where(nd.binary_dilation(solid, iterations=3), a, 0)
    ys, xs = np.nonzero(a > 0.5)
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    side = max(y1 - y0, x1 - x0)
    room = np.zeros((side, side), np.float32)
    oy, ox = (side - (y1 - y0)) // 2, (side - (x1 - x0)) // 2
    room[oy : oy + y1 - y0, ox : ox + x1 - x0] = a[y0:y1, x0:x1]
    inner = round(big * 0.90)
    room = np.asarray(Image.fromarray((room * 255).astype(np.uint8)).resize((inner, inner), Image.LANCZOS), float) / 255
    a = np.zeros((big, big))
    m = (big - inner) // 2
    a[m : m + inner, m : m + inner] = room
    a = np.clip((nd.gaussian_filter(a, 1.6) - 0.5) * 3.2 + 0.5, 0, 1)
    # Height: steep at the rim, flat inside.
    deep = nd.distance_transform_edt(a > 0.5)
    high = np.minimum(deep / 9.0, 1.0)
    high = nd.gaussian_filter(1 - (1 - high) ** 2, 1.8)
    gy, gx = np.gradient(high)
    light = np.clip(0.80 - (gx + gy) * 4.2, 0.34, 1.0)
    worn = nd.gaussian_filter(np.random.default_rng(7).normal(size=a.shape), 7) * 10
    light = np.clip(light * (1 + 0.06 * worn), 0.30, 1.0)
    shade = np.clip(nd.gaussian_filter(np.roll(a, (5, 4), (0, 1)), 7) * 1.25, 0, 1) * 0.72
    both = a + (1 - a) * shade
    tone = light * a / np.maximum(both, 1e-4)
    out = np.dstack([tone, tone, tone, both])
    # Down to its size, colours weighed by what is there.
    out[..., :3] *= out[..., 3:]
    out = out.reshape(SIGN, 4, SIGN, 4, 4).mean((1, 3))
    out[..., :3] /= np.maximum(out[..., 3:], 1e-4)
    return (np.clip(out, 0, 1) * 255 + 0.5).astype(np.uint8)


# ---- signs that a ruler draws better than a brush

S = 512


def drawn(build):
    im = Image.new("L", (S, S), 0)
    build(ImageDraw.Draw(im))
    return im


def mouse(meant):
    """A mouse whose meant part shines, a button (-1, 1) or the wheel (0); the rest is dull."""
    dull = 135

    def build(d):
        d.rounded_rectangle((116, 24, 396, 488), 138, fill=255)
        d.rounded_rectangle((144, 256, 368, 460), 110, fill=dull, corners=(False, False, True, True))
        left, right = (144, 52, 238, 200), (274, 52, 368, 200)
        for side, room in ((-1, left), (1, right)):
            if side != meant:
                d.rounded_rectangle(room, 92, fill=dull, corners=(side < 0, side > 0, False, False))
        d.rectangle((116, 200, 396, 232), fill=0)
        if meant:
            d.rectangle((240, 24, 272, 216), fill=0)
        else:
            d.rectangle((238, 52, 274, 200), fill=0)
            d.rounded_rectangle((222, 66, 290, 188), 30, fill=255)

    return build


def stick(d):
    """A thumb that can go everywhere."""
    d.ellipse((150, 150, 362, 362), fill=255)
    tip = [(256, 14), (330, 108), (182, 108)]
    for _ in range(4):
        d.polygon(tip, fill=255)
        tip = [(S - y, x) for x, y in tip]


def pinch(d):
    """Two fingers that part."""
    for turned in (False, True):
        tip, shaft = [(40, 472), (40, 284), (228, 472)], [(230, 282), (110, 402)]
        if turned:
            tip, shaft = ([(S - x, S - y) for x, y in part] for part in (tip, shaft))
        d.polygon(tip, fill=255)
        d.line(shaft, fill=255, width=60)


def finger(d):
    """A hand whose first finger taps: the others are bent, two rings go out from the tip."""
    d.rounded_rectangle((166, 262, 412, 492), 84, fill=255)
    d.rounded_rectangle((166, 104, 236, 400), 35, fill=255)
    for x, top in ((236, 232), (296, 244), (354, 262)):
        d.rounded_rectangle((x + 6, top, x + 58, 400), 26, fill=255)
    for x, top in ((239, 232), (299, 244), (357, 262)):
        d.rectangle((x - 5, top, x + 5, 330), fill=0)
    d.line((206, 430, 108, 338), fill=255, width=62)
    d.ellipse((77, 307, 139, 369), fill=255)
    for r in (70, 112):
        d.arc((201 - r, 139 - r, 201 + r, 139 + r), 200, 340, fill=255, width=18)


def close(d):
    for a, b in (((110, 110), (402, 402)), ((402, 110), (110, 402))):
        d.line((*a, *b), fill=255, width=50)
    for x, y in ((110, 110), (402, 402), (402, 110), (110, 402)):
        d.polygon([(x - 44, y), (x, y - 44), (x + 44, y), (x, y + 44)], fill=255)


def arrow(d):
    d.polygon([(256, 40), (430, 420), (256, 336), (82, 420)], fill=255)


def diamond(d):
    d.polygon([(256, 30), (400, 256), (256, 482), (112, 256)], fill=255)


def check(d):
    d.line([(96, 268), (216, 396), (424, 120)], fill=255, width=62, joint="curve")


def stairs(d):
    """Quality: bars that rise."""
    for i in range(4):
        d.polygon([(70 + i * 100, 440), (70 + i * 100, 330 - i * 84), (106 + i * 100, 294 - i * 84), (142 + i * 100, 330 - i * 84), (142 + i * 100, 440)], fill=255)


def curve(a, b, c, steps=24):
    """The points of an arc from a to c that bends towards b."""
    ts = [i / steps for i in range(steps + 1)]
    return [tuple((1 - t) ** 2 * p + 2 * t * (1 - t) * q + t * t * r for p, q, r in zip(a, b, c)) for t in ts]


def three_waves(d):
    """Three cuts of a blade, each wider than the one before."""
    for x, r, inner, less in ((236, 216, 196, 200), (166, 160, 130, 148), (110, 106, 82, 98)):
        d.ellipse((x - r, 256 - r, x + r, 256 + r), fill=255)
        d.ellipse((inner - less, 256 - less, inner + less, 256 + less), fill=0)


def scythe(d):
    d.line([(396, 490), (330, 40)], fill=255, width=34)
    d.line([(352, 300), (432, 276)], fill=255, width=26)
    d.polygon(curve((352, 44), (120, 10), (26, 236)) + curve((26, 236), (150, 112), (352, 142)), fill=255)


def deep_fissure(d):
    """A slab of ground that has burst from above."""
    d.polygon([(20, 150), (196, 150), (222, 214), (182, 268), (240, 330), (228, 404), (20, 404)], fill=255)
    d.polygon([(492, 150), (322, 150), (300, 220), (262, 262), (292, 326), (252, 404), (492, 404)], fill=255)
    d.line([(188, 266), (132, 282), (104, 262), (66, 276)], fill=0, width=13, joint="curve")
    d.line([(286, 322), (346, 310), (376, 332), (428, 318)], fill=0, width=13, joint="curve")


def soul_armour(d):
    """Breastplate, tassets and layered shoulders."""
    half = [(256, 150), *curve((256, 150), (206, 140), (198, 84)), (164, 84), *curve((164, 84), (184, 170), (136, 216))]
    half += [*curve((136, 216), (138, 300), (176, 352)), (256, 376)]
    dome = curve((152, 92), (52, 84), (34, 196)) + [(126, 206)] + curve((126, 206), (168, 170), (152, 92))
    plates = [half, dome, [(36, 210), (126, 220), (120, 254), (46, 246)], [(50, 260), (118, 268), (110, 300), (62, 294)]]
    plates += [[(172, 368), (256, 392), (256, 430), (160, 406)], [(156, 420), (256, 446), (256, 492), (140, 462)]]
    for plate in plates:
        for turned in (plate, [(S - x, y) for x, y in plate]):
            d.polygon(turned, fill=255)
    d.line([(256, 150), (256, 500)], fill=0, width=12)
    for side in (1, -1):
        d.line([(256 + side * (x - 256), y) for x, y in curve((252, 262), (196, 276), (160, 226))], fill=0, width=10)


def evade(d):
    for x in (44, 220):
        d.polygon([(x, 84), (x + 96, 84), (x + 244, 256), (x + 96, 428), (x, 428), (x + 118, 256)], fill=255)


DRAWN = {"three_waves": three_waves, "scythe": scythe, "deep_fissure": deep_fissure, "soul_armour": soul_armour, "evade": evade, "mouse_left": mouse(-1), "mouse_right": mouse(1), "finger": finger, "close": close, "arrow": arrow, "diamond": diamond, "check": check, "stairs": stairs, "mouse_wheel": mouse(0), "stick": stick, "pinch": pinch}


def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    signs = {path.stem: Image.open(path) for path in sorted((HERE / "signs").glob("*.webp"))}
    signs |= {name: drawn(build) for name, build in DRAWN.items()}
    names = {"skills": SKILLS, "things": [], "signs": list(signs)}
    sheets = {
        "skills": sheet([skill(name) for name in SKILLS], COLUMNS["skills"], SKILL),
        "signs": sheet([carve(glyph) for glyph in signs.values()], COLUMNS["signs"], SIGN),
    }
    if len(sys.argv) > 2:
        rendered = sorted(Path(sys.argv[2]).glob("*.png"))
        names["things"] = [path.stem for path in rendered]
        sheets["things"] = sheet([thing(path) for path in rendered], COLUMNS["things"], THING)
    else:
        known = (HERE / "../../assets/data/ui_icons.ron").read_text()
        names["things"] = re.findall(r'"([^"]+)"', known.split("things: [")[1].split("]")[0])
    for name, picture in sheets.items():
        picture.save(out / f"{name}.webp", quality=90 if name == "skills" else 92, method=6, exact=True)
        print(f"{name}.webp: {picture.size[0]} x {picture.size[1]}, {len(names[name])} pictures, {(out / f'{name}.webp').stat().st_size // 1024} KB")
    lines = ["// The names of the icons in assets/images, in order. Written by tools/ui/icons.py.", "("]
    for key, row in names.items():
        lines.append(f"    {key}: [")
        for i in range(0, len(row), COLUMNS[key]):
            lines.append("        " + " ".join(f'"{name}",' for name in row[i : i + COLUMNS[key]]))
        lines.append("    ],")
    (out / "ui_icons.ron").write_text("\n".join([*lines, ")"]) + "\n")


main()
