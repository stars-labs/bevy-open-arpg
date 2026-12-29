"""The bronze of the interface: orb rings, sockets, panels, buttons, rails.

    blender -b --factory-startup -P tools/ui/frames.py -- <out dir> [samples] [piece ...]

Every piece is modelled like the kit of the world (`tools/blender/kit/shapes.py`) in pixels of
a 1920 x 1080 picture, x to the right, y up, z towards the eye, and rendered at two pixels
per pixel on a transparent ground: warm light from the upper left, a blue rim from the upper
right. Writes `<piece>.png` and `<piece>.json` (size, borders of a nine-slice, named spots).
`pack.py` puts them into one picture.
"""

import json
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from forge import *  # noqa: E402, F403
from shapes import BRONZE, GLOW, GOLD, IRON, Mesh, arc  # noqa: E402
from studio import WINE, shoot  # noqa: E402

SCALE = 2  # pixels of the picture for one of the design
EMBER = np.array([1.0, 0.24, 0.03])

PIECES = {}


def piece(name, w, h, cut=None, shadow=True, **spots):
    """`cut`: borders of a nine-slice (left, top, right, bottom). Spots: x, y and radius or size, seen from the lower left corner."""

    def keep(build):
        PIECES[name] = (build, w, h, cut, shadow, spots)
        return build

    return keep


def ring(m, x, y, glass, outer, tint=1.0, letters=0, sides=96, deep=0.0, skip=()):
    """The ring of an orb or a socket, turned like the door: outer bead, dark channel (with letters), inner lip with a thread of gold."""
    w = outer - glass
    k = w / 20
    wide = 11.0 if letters else 7.5  # of the channel, in twentieths
    a = outer - (20 - wide) * 0.46 * k
    b = a - wide * k
    turned(m, x, y, [(outer, -6), (outer, 3 * k), (outer - 0.9 * k, 5.4 * k), (outer - 2.4 * k, 6.6 * k), (a + 1.2 * k, 6.2 * k), (a, 4.4 * k), (a, 1.6 * k)], BRONZE, tint, sides)
    turned(m, x, y, [(a, 1.6 * k), (b, 1.6 * k)], IRON, 0.7, sides)
    turned(m, x, y, [(b, 1.6 * k), (b, 5.6 * k), (b - 0.9 * k, 7.6 * k), (b - 2.6 * k, 8.4 * k), (glass + 2.4 * k, 8.0 * k)], BRONZE, tint, sides)
    turned(m, x, y, [(glass + 2.4 * k, 8.0 * k), (glass + 1.6 * k, 8.5 * k), (glass + 0.6 * k, 7.6 * k), (glass, 5.0 * k), (glass - 0.4 * k, -4 - deep)], GOLD, 1.0, sides)
    if letters:
        runes(m, x, y, (a + b) / 2, wide * k * 0.72, letters, 1.8 * k, skip=skip)


# ---- the bar at the bottom

ORB = (366.0, 110.0, 80.0, 104.0)  # sideways, up, glass, ring
SLOTS = (-191.0, -109.0, 109.0, 191.0)
SLOT = (62.0, 31.0, 39.0)
GREAT = (0.0, 92.0, 40.0, 52.0)
VIALS = [(141, 121), (164, 121), (187, 121), (210, 121)]
MARKS = [(17, 122), (-17, 122)]
BAR_W, BAR_H, FOOT = 1040, 256, 6
MID = BAR_W / 2


def bar_spots():
    """Seen from the lower left corner of the picture."""
    x, y, r, _ = ORB
    out = {"life": (MID - x, y, r), "power": (MID + x, y, r), "great": (MID, GREAT[1], GREAT[2]), "level": (MID, 11, 20), "line": (MID, 12, 262)}
    for i, sx in enumerate(SLOTS):
        out[f"slot{i}"] = (MID + sx, SLOT[0], SLOT[1])
        out[f"key{i}"] = (MID + sx, SLOT[0] - SLOT[2] + 1, 11)
    out["key4"] = (MID, GREAT[1] - GREAT[3] - 1, 11)
    for i, (a, far) in enumerate(VIALS):
        px, py = around(-x, y, a, far)
        out[f"vial{i}"] = (MID + px, py, 11)
    for i, (a, far) in enumerate(MARKS):
        px, py = around(x, y, a, far)
        out[f"evade{i}"] = (MID + px, py, 12)
    return {k: (round(float(u), 2), round(float(v) + FOOT, 2), round(float(w), 2)) for k, (u, v, w) in out.items()}


def bow(x, y, r0, r1, a0, a1, count=25):
    """The outline of a piece of a ring, counter-clockwise."""
    return np.vstack([arc((x, y), r1, a0, a1, count), arc((x, y), r0, a1, a0, count)])


def pier(m, x, y0, y1, wide, z):
    """A slender buttress with a pinnacle."""
    o = box(x - wide / 2, y0, x + wide / 2, y1)
    follow(m, o, [(0, -6), (0, z), (-wide * 0.22, z + wide * 0.4)], BRONZE)
    flat(m, inset(o, -wide * 0.22), z + wide * 0.4, BRONZE)
    blind_arch(m, x, y0 + 4, y1 - 9, wide * 0.52, z + wide * 0.45, 0.55, GOLD, 0.8)
    m.block((x - wide * 0.75, y1 - 1.2, -4), (x + wide * 0.75, y1 + 1.8, z + wide * 0.75), mat=BRONZE, tint=1.0, bevel=0.6, rough=0.0, chip=0.0)
    spun(m, x, y1 + 1, 90, blade, 0, wide * 2.9, wide * 1.15, z)
    for q in (-1, 1):
        spun(m, x + q * wide * 0.5, y1 + 1, 90 - q * 14, blade, 0, wide * 1.2, wide * 0.6, z - 1)


def socket(m, x, y, glass, outer, sides=72, letters=0, lift=9.0):
    """A round place for a skill, standing in front of the rail."""
    start = m.mark()
    ring(m, x, y, glass, outer, sides=sides, letters=letters)
    m.move(start, offset=(0, 0, lift))


@piece("bar", BAR_W, BAR_H, **bar_spots())
def bar(m):
    start = m.mark()
    x, y, glass, outer = ORB
    gx, gy, gg, go = GREAT
    # The rail: a low screen that swells around the great skill.
    swell = [(292, 82), (240, 82), (196, 83), (150, 86), (112, 93), (84, 107), (66, 126), (48, 143), (26, 155), (0, 159)]
    crest = curve(swell, 7)
    o = np.vstack([[(-292, 4), (292, 4)], crest, (crest * (-1, 1))[::-1][1:]])
    plate(m, inset(o, -5), 0.0, IRON, 0.55)
    follow(m, o, [(0, -8), (0, 3), (-1.2, 5.6), (-3.2, 6.8), (-5.2, 6.0), (-6.4, 3.4)], BRONZE, 1.0)
    follow(m, o, [(-6.4, 3.4), (-7.0, 4.4), (-7.9, 4.2), (-8.4, 0)], GOLD, 0.9)
    # The sun of the door behind the great skill.
    for k in range(32):
        a = 90 + 360 * k / 32
        long = {0: 15.0, 2: 9.0}.get(k % 4, 5.5)
        spun(m, gx, gy, a, blade, go - 3, go + long, 7.0 if k % 4 == 0 else 5.0, 2.5, GOLD if k % 2 == 0 else BRONZE, 0.9, wave=0.16 if k % 4 == 2 else 0.0)
    # Buttresses between the sockets, windows at the ends.
    for s in (-1, 1):
        pier(m, s * 150, 20, 84, 7, 5.0)
        pier(m, s * 67.5, 20, 100, 7, 5.0)
        for ax, spring in ((246, 56), (264, 52)):
            blind_arch(m, s * ax, 24, spring, 14, 1.0, 1.2, BRONZE)
            blind_arch(m, s * ax, 24, spring - 1, 8, 0.8, 0.55, GOLD, 0.8)
        pier(m, s * 236, 20, 82, 5.5, 4.0)
    # The groove of experience in the foot.
    foot = np.array([(-306, -2), (306, -2), (306, 8), (296, 20), (-296, 20), (-306, 8)], float)
    plate(m, inset(foot, -3), 5.0, IRON, 0.6)
    follow(m, foot, [(0, -8), (0, 6), (-1.2, 9), (-3.0, 10.0), (-4.4, 9.0), (-5.0, 5)], BRONZE, 1.0)
    groove = np.array([(-272, 12), (-267, 8.2), (267, 8.2), (272, 12), (267, 15.8), (-267, 15.8)], float)
    follow(m, groove, [(2.4, 5), (2.0, 7.6), (1.0, 8.4), (0.3, 7.6), (0, 4.6)], GOLD, 0.9)
    flat(m, inset(groove, 0.4), 5.2, IRON, 0.2)
    for sx in SLOTS:
        socket(m, sx, SLOT[0], SLOT[1], SLOT[2])
        for a in (45, 135, 225, 315):
            spun(m, sx, SLOT[0], a, blade, SLOT[2] - 6.5, SLOT[2] + 5, 6, 12)
    socket(m, gx, gy, gg, go, 96)
    for a in (45, 135, 225, 315):
        s2 = m.mark()
        talon(m, gx, gy, a, go - 5, gg - 9, 0.62, 8.0)
        m.move(s2, offset=(0, 0, 9))
    # Orbs.
    front = m.mark()
    for s in (-1, 1):
        ox = s * x
        ring(m, ox, y, glass, outer, letters=54, deep=6, sides=128)
        for a in (45, 135, 225, 315):
            talon(m, ox, y, a, outer - 11, glass - 17, 1.15, 9)
        # A crown of rays on top, the leg below.
        for d, long, wide in ((0, 34, 13), (-9, 22, 9), (9, 22, 9), (-17, 13, 7), (17, 13, 7)):
            spun(m, ox, y, 90 + d, blade, outer - 6, outer + long, wide, 2, BRONZE if d else GOLD, 1.0)
        medallion(m, ox, y + outer - 2, 9.5, 8)
        leg = np.array([(ox - 62, -4), (ox + 62, -4), (ox + 54, 7), (ox + 34, 13), (ox + 24, 22), (ox - 24, 22), (ox - 34, 13), (ox - 54, 7)], float)
        plate(m, inset(leg, -3), 1.0, IRON, 0.8)
        follow(m, leg, [(0, -8), (0, 3), (-1.3, 6), (-3.2, 6.8), (-4.6, 5.4), (-5.2, 1)], BRONZE, 1.0)
        # Wings of the ring: cups for flasks on one side, bezels for evasions on the other.
        mid = 180 if s < 0 else 0
        wing = bow(ox, y, outer - 4, outer + 19, mid - 50, mid + 50)
        start2 = m.mark()
        flat(m, inset(wing, -3), 0.0, IRON, 0.5)
        follow(m, wing, [(0, -6), (0, 2), (-1.1, 4.6), (-2.8, 5.4), (-4.2, 4.4), (-4.8, 0)], BRONZE, 1.0)
        for e in (-1, 1):
            at = around(ox, y, mid + e * 50, outer + 7)
            spun(m, *at, mid + e * 140, blade, -3, 22, 13, 1)
            medallion(m, *at, 5.5, 4)
        m.move(start2, offset=(0, 0, -3))
    for a, far in VIALS:
        px, py = around(-x, y, a, far)
        turned(m, px, py - 14, [(8.6, -4), (8.6, 6), (7.6, 8.6), (5.8, 9.2), (4.6, 7), (4.4, 2)], BRONZE, 1.0, 24)
        turned(m, px, py - 14, [(4.6, 2), (0, 2)], IRON, 0.2, 16)
    for a, far in MARKS:
        px, py = around(x, y, a, far)
        o = lozenge(px, py, 28, 42)
        flat(m, inset(o, -4), 4.0, IRON, 0.12)
        follow(m, o, [(0, -5), (0, 5), (-1.1, 7.8), (-2.8, 8.6), (-4.2, 7.4)], BRONZE)
        follow(m, o, [(-4.2, 7.4), (-4.9, 8.0), (-5.9, 7.0), (-6.4, 4)], GOLD)
    for a in (0, 38, -38):
        medallion(m, *around(x, y, a, outer + 7.5), 4.4, 3)
    m.move(front, offset=(0, 0, 12))
    # Small shields for the letters of the keys, the diamond of the level.
    for sx, sy in [(q, SLOT[0] - SLOT[2] + 1) for q in SLOTS] + [(0, gy - go - 1)]:
        shield(m, sx, sy, 23, 16, 19.0)
    diamond(m, 0, 11, 50, 34, 15.0)
    m.move(start, offset=(MID, FOOT, 0))


def shield(m, x, y, w, h, z):
    o = np.array([(x - w / 2 + 4, y - h / 2), (x + w / 2 - 4, y - h / 2), (x + w / 2, y), (x + w / 2 - 4, y + h / 2), (x - w / 2 + 4, y + h / 2), (x - w / 2, y)], float)
    flat(m, inset(o, -1.5), z, IRON, 0.5)
    follow(m, o, [(0.6, -6), (0.6, z), (0, z + 1.6), (-1.0, z + 2.0), (-1.9, z + 1.3), (-2.2, z)], BRONZE, 1.0)


def diamond(m, x, y, w, h, z):
    o = lozenge(x, y, w, h)
    flat(m, inset(o, -5), z - 2, IRON, 0.22)
    follow(m, o, [(0, -6), (0, z), (-1.2, z + 2.6), (-3.0, z + 3.2), (-4.2, z + 2.0)], BRONZE)
    follow(m, o, [(-4.2, z + 2.0), (-4.9, z + 2.6), (-5.8, z + 1.8), (-6.4, z - 2)], GOLD)
    for a in (0, 90, 180, 270):
        at = (x + math.cos(math.radians(a)) * w / 2, y + math.sin(math.radians(a)) * h / 2)
        stud(m, *at, z - 1, 3.0, GOLD)


# ---- what stands alone


@piece("over_great", 84, 84, shadow=False)
def over_great(m):
    """What reaches over the picture of the great skill."""
    for a in (45, 135, 225, 315):
        talon(m, 42, 42, a, GREAT[3] - 5, GREAT[2] - 9, 0.62, 17.0)


@piece("bowl", 72, 72, glass=(36, 36, 22))
def bowl(m):
    """The life of the spirit."""
    ring(m, 36, 36, 22, 30)
    for a in (90, 210, 330):
        talon(m, 36, 36, a, 26, 15, 0.45, 6)


NORTH = 129.8  # degrees: the picture looks north-east


@piece("map", 300, 300, glass=(150, 150, 108))
def map_ring(m):
    c = 150
    ways = [NORTH + 90 * k for k in range(4)]
    ring(m, c, c, 108, 131, letters=72, sides=144, skip=[(w, 6) for w in ways])
    for k, w in enumerate(ways):
        at = around(c, c, w, 121)
        spun(m, *at, w, blade, 4, 27 if k == 0 else 15, 15 if k == 0 else 10, 5, GOLD if k == 0 else BRONZE)
        spun(m, *at, w + 180, blade, 4, 20 if k == 0 else 12, 10 if k == 0 else 7, 5, GOLD if k == 0 else BRONZE)
        for q in (-1, 1):
            spun(m, *at, w + q * 78, blade, 3, 17 if k == 0 else 12, 8, 4, BRONZE)
        medallion(m, *at, 9 if k == 0 else 6.5, 9)


def round_frame(m, size, glass, letters=0, talons=0, reach=5):
    c = size / 2
    outer = c - 4
    ring(m, c, c, glass, outer, letters=letters, sides=80)
    for k in range(talons):
        talon(m, c, c, 45 + 360 / talons * k, outer - (outer - glass) * 0.42, glass - reach, (outer - glass) / 20, (outer - glass) * 0.42)


@piece("round_l", 124, 124, glass=(62, 62, 44))
def round_l(m):
    round_frame(m, 124, 44, 30, 4, 9)


@piece("round_m", 76, 76, glass=(38, 38, 27))
def round_m(m):
    round_frame(m, 76, 27)


@piece("round_s", 44, 44, glass=(22, 22, 15))
def round_s(m):
    round_frame(m, 44, 15)


@piece("crown", 116, 116, glass=(58, 58, 33))
def crown(m):
    """The last talent of a branch: the sun of the door."""
    c = 58
    for k in range(24):
        a = 90 + 15 * k
        spun(m, c, c, a, blade, 38, {0: 56.0, 2: 51.0}.get(k % 4, 47.5), 8.0 if k % 4 == 0 else 5.5, 0.0, GOLD if k % 2 == 0 else BRONZE, 0.9)
    ring(m, c, c, 33, 43, sides=80)


@piece("panel", 440, 440, cut=(140, 140, 140, 140))
def panel(m):
    """Border of a page: the bands of the door laid straight, a spandrel with a small sun in every corner."""
    e, c = 12, 220
    f = 2 * c - e
    o = box(e, e, f, f, 18)
    follow(m, o, [(0, -8), (0, 3), (-1.0, 5.6), (-2.6, 6.8), (-5.0, 6.6), (-6.2, 5.0), (-6.2, 1.4)], BRONZE)
    follow(m, o, [(-6.2, 1.4), (-15.4, 1.4)], IRON, 0.7)
    follow(m, o, [(-15.4, 1.4), (-15.4, 5.4), (-16.2, 7.2), (-17.6, 7.8), (-19.0, 7.2)], BRONZE)
    follow(m, o, [(-19.0, 7.2), (-19.6, 7.8), (-20.6, 7.0), (-21.2, 4.6), (-21.6, -5)], GOLD, 0.95)
    for k, (a, b) in enumerate((((80, f - 10.8), (f - 68, f - 10.8)), ((f - 68, e + 10.8), (80, e + 10.8)), ((e + 10.8, 80), (e + 10.8, f - 68)), ((f - 10.8, f - 68), (f - 10.8, 80)))):
        rune_line(m, a, b, 6.4, 28, 1.6, seed=k + 3)
    far = 96.0  # where the arch of a spandrel meets the edges
    for sx, sy in ((1, 1), (-1, 1), (-1, -1), (1, -1)):
        kx, ky = c + sx * (c - e - 19), c + sy * (c - e - 19)  # the inner corner
        mx, my = kx - sx * far, ky - sy * far
        a0 = math.degrees(math.atan2(sy, sx)) - 45
        inner = arc((mx, my), far, a0, a0 + 90, 21)
        fill = np.vstack([inner, [(kx, ky)]])
        flat(m, fill, 1.0, IRON, 0.6)
        for r_, z, thick, mat in ((far, 3.0, 2.6, BRONZE), (far - 3.0, 2.2, 1.1, GOLD)):
            line = arc((mx, my), r_, a0, a0 + 90, 25)
            wire(m, np.column_stack([line, np.full(25, z)]), thick, mat)
        px, py = kx - sx * 9, ky - sy * 9
        way = math.degrees(math.atan2(-sy, -sx))
        for d, long, wide, mat in ((0, 29, 8, GOLD), (-24, 25, 5.5, BRONZE), (24, 25, 5.5, BRONZE), (-45, 58, 8.5, GOLD), (45, 58, 8.5, GOLD), (180, 25, 11, BRONZE), (-90, 20, 8, BRONZE), (90, 20, 8, BRONZE), (-135, 18, 8, BRONZE), (135, 18, 8, BRONZE)):
            spun(m, px, py, way + d, blade, 5, long, wide, 5.0, mat)
        medallion(m, px, py, 11, 9)


@piece("card", 128, 128, cut=(40, 40, 40, 40))
def card(m):
    """Border of a small sheet: a thin bar with cut corners and a stud in each."""
    o = box(6, 6, 122, 122, 14)
    follow(m, o, [(0, -5), (0, 2), (-1.0, 4.2), (-2.6, 4.8), (-4.0, 4.0), (-4.6, 1.6)], BRONZE)
    follow(m, o, [(-4.6, 1.6), (-6.6, 1.2)], IRON, 0.6)
    follow(m, o, [(-6.6, 1.2), (-7.0, 2.4), (-7.7, 2.6), (-8.4, 1.8), (-8.6, -4)], GOLD, 0.95)
    for sx, sy in ((1, 1), (-1, 1), (-1, -1), (1, -1)):
        cx, cy = 64 + sx * 51.5, 64 + sy * 51.5
        p = lozenge(cx, cy, 14, 14)
        follow(m, p, [(0, -4), (0, 5), (-1.6, 7.4)], BRONZE)
        flat(m, inset(p, -1.6), 7.4, BRONZE)
        stud(m, cx, cy, 7, 2.4, GOLD)


def slot(m, size, cut, back=0.16):
    o = box(3, 3, size - 3, size - 3, cut)
    flat(m, inset(o, -5), -1.5, IRON, back)
    follow(m, o, [(0, -5), (0, 2), (-1.1, 4.4), (-2.8, 5.0), (-4.2, 4.0), (-4.8, 1.8)], BRONZE)
    follow(m, o, [(-4.8, 1.8), (-5.4, 2.6), (-6.2, 2.0), (-6.8, -1.5)], GOLD, 0.9)


@piece("slot", 76, 76, cut=(20, 20, 20, 20))
def slot_m(m):
    slot(m, 76, 7)


@piece("place", 100, 100, cut=(30, 30, 30, 30))
def slot_l(m):
    """Where something worn lies: the frame of a slot with a small sun at each corner."""
    slot(m, 100, 11)
    for a in (45, 135, 225, 315):
        x, y = around(50, 50, a, 58)
        for d, long in ((0, 9), (180, 15), (-45 - 90, 20), (45 + 90, 20)):
            spun(m, x, y, a + d, blade, 1, long, 5, 4, GOLD if long == 20 else BRONZE)
        medallion(m, x, y, 5.2, 5)


def button(m, w, h, state):
    """A bar with pointed ends. `state`: idle, over, down, off."""
    e = h * 0.42
    o = np.array([(8 + e, 8), (w - 8 - e, 8), (w - 8, h / 2), (w - 8 - e, h - 8), (8 + e, h - 8), (8, h / 2)], float)
    dark = {"off": 0.45, "down": 0.85}.get(state, 1.0)
    z = -3.0 if state == "down" else 2.5
    follow(m, o, [(0, -6), (0, 3), (-1.2, 5.6), (-3.2, 6.4), (-5.0, 5.2), (-5.6, 2.4)], BRONZE, dark)
    follow(m, o, [(-5.6, 2.4), (-6.2, 3.4), (-7.0, 3.2), (-7.6, 1.6)], IRON if state == "off" else GOLD, dark)
    inner = inset(o, -7.6)
    follow(m, inner, [(0, 1.6), (-0.4, -5), (-1.6, -5), (-3.4, z)], IRON, 0.5)
    flat(m, inset(inner, -3.4), z, IRON, 0.62 if state != "over" else 0.75)
    if state in ("over", "down"):
        follow(m, inner, [(-0.5, -4.2), (-1.6, -4.2)], GLOW, EMBER if state == "over" else EMBER * 0.6)
    for x in (8 + 1, w - 8 - 1):
        p = lozenge(x, h / 2, 14, 18)
        follow(m, p, [(0, -4), (0, 6), (-1.6, 9)], BRONZE, dark)
        flat(m, inset(p, -1.6), 9, BRONZE, dark)
        stud(m, x, h / 2, 8.6, 2.4, IRON if state == "off" else (GLOW if state == "over" else GOLD), EMBER if state == "over" else 1.0)


for state in ("idle", "over", "down", "off"):
    piece(f"button_{state}", 200, 68, cut=(60, 0, 60, 0))(lambda m, s=state: button(m, 200, 68, s))


def tab(m, lit):
    """A pointed plate that hangs from the rail of the pages."""
    w, h = 176, 62
    o = np.array([(10, 54), (22, 12), (88 - 14, 12), (88, 5), (88 + 14, 12), (w - 22, 12), (w - 10, 54)], float)
    follow(m, o, [(0, -6), (0, 2), (-1.2, 4.6), (-3.0, 5.4), (-4.6, 4.2), (-5.2, 1.4)], BRONZE, 1.0 if lit else 0.7)
    follow(m, o, [(-5.2, 1.4), (-5.8, 2.4), (-6.6, 2.2), (-7.2, 0)], GOLD if lit else IRON)
    flat(m, inset(o, -6.5), 0.4, IRON, 0.75 if lit else 0.35)
    if lit:
        wire(m, [(30, 17.5, 2.0), (w - 30, 17.5, 2.0)], 1.0, GLOW, EMBER)


piece("tab_idle", 176, 62, cut=(40, 0, 40, 0))(lambda m: tab(m, False))
piece("tab_lit", 176, 62, cut=(40, 0, 40, 0))(lambda m: tab(m, True))


@piece("track", 160, 28, cut=(24, 0, 24, 0))
def track(m):
    o = np.array([(4, 14), (12, 7), (148, 7), (156, 14), (148, 21), (12, 21)], float)
    follow(m, o, [(0, -4), (0, 2), (-1.0, 4), (-2.4, 4.4), (-3.2, 3)], BRONZE)
    follow(m, o, [(-3.2, 3), (-3.8, 3.2), (-4.4, -2)], GOLD, 0.9)
    flat(m, inset(o, -4), -2, IRON, 0.12)


@piece("knob", 40, 52)
def knob(m):
    o = lozenge(20, 26, 28, 40)
    follow(m, o, [(0, -4), (0, 6), (-1.4, 9), (-3.4, 9.8), (-4.8, 8.4)], BRONZE)
    follow(m, o, [(-4.8, 8.4), (-5.6, 9.2), (-6.6, 7)], GOLD)
    turned(m, 20, 26, [(7.5, 5), (6.5, 9), (4, 11.5), (0, 12.5)], GLOW, EMBER, 6, 0.2)
    flat(m, inset(o, -6), 5.5, IRON, 0.3)


def check(m, on):
    o = lozenge(26, 26, 44, 44)
    follow(m, o, [(0, -4), (0, 3), (-1.2, 5.4), (-3.2, 6.2), (-4.8, 5)], BRONZE)
    follow(m, o, [(-4.8, 5), (-5.6, 5.6), (-6.6, 4.6), (-7.2, -1)], GOLD)
    flat(m, inset(o, -6.6), -1, IRON, 0.14)
    if on:
        p = lozenge(26, 26, 19, 19)
        follow(m, p, [(0, -1), (0, 2), (-4.5, 7)], GLOW, EMBER, 0.95)
        flat(m, inset(p, -4.5), 7, GLOW, EMBER)


piece("check_off", 52, 52)(lambda m: check(m, False))
piece("check_on", 52, 52)(lambda m: check(m, True))


@piece("flourish", 600, 64)
def flourish(m):
    """The ornament under a title: the sun of the door with two long blades."""
    c, y = 300, 32
    for s in (0, 180):
        spun(m, c, y, s, blade, 14, 292, 7.5, 2.0, GOLD, 1.0, high=4.5)
        for d, long, wide in ((13, 66, 6), (-13, 66, 6), (27, 40, 6), (-27, 40, 6), (44, 28, 5), (-44, 28, 5)):
            spun(m, c, y, s + d, blade, 14, long, wide, 1.0, BRONZE)
        for d in (112, 168):
            q = c + (d if s == 0 else -d)
            p = lozenge(q, y, 11, 15)
            follow(m, p, [(0, -2), (0, 5), (-1.6, 7.5)], BRONZE)
            flat(m, inset(p, -1.6), 7.5, BRONZE)
    for d in (68, 90, 112, 248, 270, 292):
        spun(m, c, y, d, blade, 14, 29 if d in (90, 270) else 23, 6 if d in (90, 270) else 4.5, 1.0, GOLD if d in (90, 270) else BRONZE)
    medallion(m, c, y, 16, 4)


@piece("rule", 320, 18, cut=(70, 0, 150, 0))
def rule(m):
    """A thin line between two parts of a page."""
    y = 9
    wire(m, [(6, y, 1), (60, y, 2), (160, y, 2.4), (260, y, 2), (314, y, 1)], [0.3, 0.9, 1.1, 0.9, 0.3], GOLD, 0.9)
    p = lozenge(26, y, 10, 10)
    follow(m, p, [(0, -2), (0, 3), (-1.4, 5)], BRONZE)
    flat(m, inset(p, -1.4), 5, BRONZE)


@piece("boss", 880, 84, fill=(440, 34, 366), crest=(440, 34, 18))
def boss(m):
    """The bar of a boss: a long groove between two suns of the door."""
    y, half = 34, 372
    o = np.array([(440 - half - 14, y), (440 - half, y - 14), (440 + half, y - 14), (440 + half + 14, y), (440 + half, y + 14), (440 - half, y + 14)], float)
    flat(m, inset(o, -4), -3, IRON, 0.10)
    follow(m, o, [(0, -6), (0, 3), (-1.2, 5.6), (-3.0, 6.4), (-4.6, 5.2), (-5.2, 2.4)], BRONZE)
    follow(m, o, [(-5.2, 2.4), (-5.8, 3.4), (-6.8, 2.6), (-7.2, -3)], GOLD, 0.95)
    for s in (-1, 1):
        x, out = 440 + s * (half + 8), 90 - s * 90
        for d, long, wide, mat in ((0, 50, 11, GOLD), (24, 36, 8, BRONZE), (-24, 36, 8, BRONZE), (50, 30, 7, BRONZE), (-50, 30, 7, BRONZE), (80, 27, 7, GOLD), (-80, 27, 7, GOLD), (110, 24, 6, BRONZE), (-110, 24, 6, BRONZE)):
            spun(m, x, y, out + d, blade, 12, long, wide, 3, mat)
        medallion(m, x, y, 16, 6)
    # A gable of rays over the middle, for the name above.
    for d, long, wide in ((0, 34, 9), (-22, 26, 7), (22, 26, 7), (-44, 24, 6), (44, 24, 6), (-66, 40, 6), (66, 40, 6)):
        spun(m, 440, y + 12, 90 + d, blade, 4, long, wide, 3, BRONZE if d % 44 else GOLD)
    medallion(m, 440, y + 13, 8, 6)


@piece("notch", 20, 36)
def notch(m):
    """Marks on the bar of a boss where the fight changes."""
    o = lozenge(10, 18, 12, 28)
    follow(m, o, [(0, -3), (0, 4), (-1.6, 7)], BRONZE)
    flat(m, inset(o, -1.6), 7, BRONZE)
    stud(m, 10, 18, 6.5, 2.2, GOLD)


@piece("niche", 148, 184, glass=(74, 74, 50))
def niche(m):
    """A pointed niche for the face of who speaks."""
    o = ship(74, 18, 96, 112, 0.9)
    follow(m, o, [(0, -8), (0, 3), (-1.2, 5.8), (-3.4, 6.8), (-5.4, 6.0), (-6.2, 1.6)], BRONZE)
    follow(m, o, [(-6.2, 1.6), (-9.6, 1.6)], IRON, 0.7)
    follow(m, o, [(-9.6, 1.6), (-9.6, 5.0), (-10.6, 6.8), (-12.2, 7.0)], BRONZE)
    follow(m, o, [(-12.2, 7.0), (-13.0, 7.4), (-14.0, 6.4), (-14.6, 3), (-14.8, -6)], GOLD)
    for d, long, wide in ((0, 27, 9), (-24, 20, 7), (24, 20, 7), (-52, 20, 6), (52, 20, 6), (180, 20, 7)):
        spun(m, 74, 158, 90 + d, blade, 3, long, wide, 4, BRONZE if d % 48 else GOLD)
    medallion(m, 74, 158, 7.5, 7)
    p = np.array([(4, 6), (144, 6), (138, 14), (130, 22), (18, 22), (10, 14)], float)
    follow(m, p, [(0, -6), (0, 6), (-1.4, 9), (-3.4, 9.8), (-4.6, 8)], BRONZE)
    flat(m, inset(p, -4.6), 8, IRON, 0.6)
    for x in (20, 74, 128):
        medallion(m, x, 14, 6.0, 9)


@piece("key", 40, 36, cut=(15, 0, 15, 0))
def key(m):
    shield(m, 20, 18, 34, 26, 4.0)


@piece("gauge", 240, 30, cut=(28, 0, 28, 0))
def gauge(m):
    """Life and resource on a phone."""
    o = np.array([(3, 15), (12, 4), (228, 4), (237, 15), (228, 26), (12, 26)], float)
    follow(m, o, [(0, -5), (0, 3), (-1.0, 5), (-2.4, 5.4), (-3.4, 4)], BRONZE)
    follow(m, o, [(-3.4, 4), (-4.0, 4.4), (-4.8, 3), (-5, -5)], GOLD, 0.95)


@piece("medal", 60, 48)
def medal(m):
    diamond(m, 30, 24, 52, 40, 4.0)


@piece("pip_off", 28, 40)
def pip(m):
    o = lozenge(14, 20, 15, 26)
    follow(m, o, [(0, -2), (0, 1), (-5.5, 3.6)], IRON, 0.7, 0.95)
    flat(m, inset(o, -5.5), 3.6, IRON, 0.7)


@piece("pip_on", 28, 40)
def pip_lit(m):
    o = lozenge(14, 20, 15, 26)
    follow(m, o, [(0, -2), (0, 1), (-5.5, 4.6)], GLOW, EMBER * 0.9, 0.95)
    flat(m, inset(o, -5.5), 4.6, GLOW, EMBER)


def vial(m, full):
    """A stoppered flask of glass."""
    x = 16
    body = [(0.01, 4), (4.5, 4.4), (8.2, 7), (9.6, 12), (9.0, 17), (6.4, 21), (3.6, 23.6), (3.2, 29), (4.4, 30)]
    start = m.mark()
    if full:
        m.lathe([(r, h) for r, h in body if h <= 17] + [(0.01, 17.6)], WINE, 28, (0, 0, 0), 1.0, cap=False)
        m.lathe([(r, h) for r, h in body if h >= 17], IRON, 28, (0, 0, 0), 1.7, cap=False)
    else:
        m.lathe(body, IRON, 28, (0, 0, 0), 0.8, cap=False)
    m.lathe([(4.4, 29.4), (4.8, 30.4), (4.4, 31.6), (3.4, 32)], BRONZE, 20, (0, 0, 0), 1.0, cap=False)
    m.lathe([(3.0, 31), (3.4, 35), (2.6, 37.4), (0.01, 38)], GOLD if full else IRON, 16, (0, 0, 0), 0.8, cap=False)
    m.lathe([(3.7, 24.6), (4.6, 25.2), (4.6, 26.2), (3.7, 26.8)], BRONZE, 20, (0, 0, 0), 1.0, cap=False)
    m.move(start, offset=(x, 0, 0))


piece("vial_on", 32, 42)(lambda m: vial(m, True))
piece("vial_off", 32, 42)(lambda m: vial(m, False))


@piece("stick", 184, 184)
def stick(m):
    c = 92
    ring(m, c, c, 71, 87, letters=44)
    for a in (0, 90, 180, 270):
        at = around(c, c, a, 80)
        spun(m, *at, a + 180, blade, 3, 24, 9, 4, GOLD)
        spun(m, *at, a, blade, 3, 11, 8, 4, BRONZE)
        medallion(m, *at, 6.0, 7)


@piece("thumb", 88, 88)
def thumb(m):
    c = 44
    turned(m, c, c, [(40, -4), (40, 3), (38.4, 7), (35, 9), (31, 8), (29, 5)], BRONZE, 1.0, 64)
    turned(m, c, c, [(29, 5), (28, 5.8), (26.4, 4)], GOLD, 1.0, 64)
    turned(m, c, c, [(26.4, 4), (18, 2.6), (8, 2), (0, 1.8)], IRON, 0.9, 64)
    for k in range(16):
        spun(m, c, c, 90 + 22.5 * k, blade, 6, 21 if k % 4 == 0 else (16 if k % 2 == 0 else 12), 5, 3, GOLD if k % 2 == 0 else BRONZE)
    medallion(m, c, c, 8, 4)


@piece("cursor", 40, 48)
def cursor(m):
    """The pointer: a short blade whose tip is the spot."""
    a = math.radians(-58)
    start = m.mark()
    o = np.array([(0, 0), (7.5, -13), (6.0, -29), (-6.0, -29), (-7.5, -13)], float)[::-1]
    follow(m, o, [(0, -1), (-5.6, 5.5)], BRONZE, 1.5, 0.95)
    flat(m, inset(o, -5.6), 5.5, BRONZE, 1.5)
    follow(m, o, [(1.3, -2), (1.3, 0.4), (0, 0.6)], GOLD, 1.0)
    m.rod(np.array([(-10, -30, 1), (0, -31.5, 3), (10, -30, 1)]), [1.6, 2.8, 1.6], GOLD, 8)
    m.rod(np.array([(0, -31, 2), (0, -41, 2)]), 2.8, IRON, 8, 1.6)
    stud(m, 0, -42.5, 0, 3.8, GOLD)
    b = math.radians(28)
    m.move(start, np.array([[math.cos(b), -math.sin(b), 0], [math.sin(b), math.cos(b), 0], [0, 0, 1]]), (5, 44, 0))


def main():
    args = sys.argv[sys.argv.index("--") + 1 :]
    out = Path(args[0])
    out.mkdir(parents=True, exist_ok=True)
    rest = args[1:]
    samples = int(rest.pop(0)) if rest and rest[0].isdigit() else 96
    for name in rest or PIECES:
        build, w, h, cut, shadow, spots = PIECES[name]
        m = Mesh(name)
        build(m)
        shoot(out / f"{name}.png", m, w, h, SCALE, samples, far=cut is not None)
        (out / f"{name}.json").write_text(json.dumps({"size": [w, h], "cut": cut, "shadow": shadow, "spots": spots}))


main()
