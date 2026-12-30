#!/usr/bin/env python3
"""Chapter II, the Hollow Bastion: a fortress of singers on a rock in a drowned valley.

    python3 tools/world/bastion.py <out dir>      writes bastion.map and bastion.jpg

From the shore in the south-west the causeway leads over black water to the gate, in
which the great bell lies wedged since it fell; one enters through its crack. Behind it
the court of bells: west the graves of the ringers, east the rampart above the drowned
garden, north the choir hall. Hall and rampart meet at the bell court. From there the
bridge crosses the drowned town to the soul font, and behind the font lies the hall in
which the Matron waits under a broken rose window.

The camera looks north-east and sees what lies lower much farther than what lies level.
Causeway and gate are turned so that the way runs straight up the picture; the bridge
runs straight across it.
"""

import math
import sys

import numpy as np

from land import COBBLES, CRAZED, DIRT, FLAGS, MOSS, MUD, RUBBLE, STRAW, Land, smooth

L = Land("bastion", -98, -154, 98, 112, seed=23)
R = L.rng

LAKE, DOWN, UP, TOP = -5.0, -1.7, 1.7, 3.4
SEEN = 320  # who looks this way looks at the camera


class Frame:
    """A place with a north of its own: everything in its metres and its angles."""

    def __init__(self, x, z, turn):
        self.x, self.z, self.turn = x, z, turn
        self.c, self.s = math.cos(math.radians(turn)), math.sin(math.radians(turn))

    def at(self, x, z):
        return self.x + self.c * x + self.s * z, self.z - self.s * x + self.c * z

    def rect(self, x, z, w, d, turn=0.0, round_=0.0):
        return L.rect(*self.at(x, z), w, d, self.turn + turn, round_)

    def disc(self, x, z, r):
        return L.disc(*self.at(x, z), r)

    def put(self, piece, x, z, turn=0.0, *more, **named):
        return L.put(piece, *self.at(x, z), self.turn + turn, *more, **named)

    def wall(self, ax, az, bx, bz, *more, **named):
        L.wall(*self.at(ax, az), *self.at(bx, bz), *more, **named)

    def anchor(self, name, x, z, turn=0.0):
        L.anchor(name, *self.at(x, z), (self.turn + turn) % 360)

    def pack(self, name, x, z, *more):
        L.pack(name, *self.at(x, z), *more)


C = Frame(-8, 14, 320.19)  # the causeway: the gate is its origin, the way comes from +z
D = Frame(38, -42, 50.19)  # the bridge: it leaves the bell court towards -z

EDGE = 0.55  # a quay stands this far inside the edge of its way
EVEN, HANG, TORN = "quay", "quay_chain", "quay_torn"

# ---- the lie of the land

shore = C.rect(0, 141, 400, 107) + L.noise(16) * 3.4 + L.noise(5) * 0.8
deck = C.rect(0, 55.5, 7.0, 67)
refuges = np.minimum(C.rect(0, 58, 15.0, 8.0), C.rect(0, 35, 15.0, 8.0))
fore = C.rect(0, 13.0, 25, 18.6)
gate = C.rect(0, 0, 42, 9)
court = L.poly([(-20.3, 3.8), (-20, -13.5), (19, -13.5), (19, 14), (4.3, 24.2)])
hall = L.rect(1, -32, 25, 37)
crypt = L.rect(-35, -8, 24, 22)
garden = L.rect(31, -12.5, 27, 27)
rampart = np.minimum(L.rect(36.5, 6, 34, 7), L.rect(50, -10, 7, 39))
tower = L.rect(64.3, 5, 8, 8)
bells = np.minimum(L.disc(38, -42, 15.5), L.rect(50, -31.5, 5, 5))
passage = L.rect(18.2, -41, 11, 6)
bridge = D.rect(0, -31.5, 5.4, 36)
halfway = D.rect(0, -32, 11.4, 8)
FX, FZ = D.at(0, -64)
font = L.disc(FX, FZ, 12.6)
MX, MZ = FX, FZ - 40
throne = L.rect(MX, MZ + 1.5, 37, 45)
landing = D.rect(0, -48.3, 7, 7)

rock = np.minimum.reduce([fore, gate, court, hall, crypt, garden, rampart, tower, bells, passage])
rock2 = np.minimum.reduce([font, throne, L.rect(FX, FZ - 14.2, 6, 5), landing])
isle = np.minimum(rock, rock2)
cliff = L.noise(9) * 1.5 + L.noise(3) * 0.4
hard = lambda distance: (distance <= 0).astype(float)

L.h[:] = LAKE
L.level(L.mask(shore, 7), 0.3)
L.h += L.mask(shore + 5, 6) * (L.noise(12) * 0.7 + L.noise(4) * 0.15)
road = L.road([C.at(4, 130), C.at(-1.5, 108), C.at(0, 96), C.at(0, 88)], 4.4)
road = np.minimum(road, L.road([C.at(-0.5, 99), C.at(12, 95.5), C.at(28, 98.5)], 2.6, worn=0.8))
L.level(L.mask(isle - 3.6 + cliff, 3.0), -3.0)
L.level(L.mask(isle - 1.9 + cliff * 0.5, 2.0), -1.2)

L.level(hard(deck), 0.0)
L.level(hard(refuges), 0.0)
HOLES = ((2.3, 68.6, 4.4, 5.2), (-2.4, 46.4, 4.2, 5.2))
for x, z, w, d in HOLES:
    L.level(hard(C.rect(x, z, w, d)), LAKE)

L.level(L.mask(fore - 0.3, 0.8), 0.0)
L.level(L.mask(gate - 0.5, 1.2), 0.0)
L.level(L.mask(court - 0.4, 1.2), 0.0)
L.level(L.mask(crypt - 0.4, 1.0), DOWN)
L.level(L.mask(garden - 0.2, 1.0), DOWN)
L.h -= L.mask(garden + 3, 3) * smooth(L.noise(6) * 1.5) * 0.28
pond = np.minimum.reduce([L.disc(25.4, -17.4, 3.9), L.disc(29.6, -18.4, 2.3), L.disc(39.6, -15.6, 2.9), L.disc(34.2, -5.6, 3.0), L.disc(37.6, -3.4, 2.0)]) + L.noise(3) * 0.5
pond = np.maximum(pond, garden + 0.8)
L.h -= L.mask(pond, 0.9) * 0.22
L.level(L.mask(hall - 0.6, 1.0), UP)
L.level(L.mask(passage - 0.3, 0.8), UP)
L.level(L.mask(rampart - 0.3, 0.8), UP)
L.level(L.mask(bells - 0.4, 1.0), TOP)
L.level(L.mask(L.rect(22.4, -41, 4.6, 6) - 0.2, 0.4), TOP)
L.level(L.mask(tower - 0.2, 0.8), UP + 3.4)
L.level(hard(np.minimum(bridge, halfway)), TOP)
L.level(L.mask(font - 0.4, 1.0), UP)
L.level(L.mask(throne - 0.6, 1.0), TOP)
L.level(L.mask(landing, 0.8), TOP)

# Stairs: the front low, the back high.
STAIRS = []


def stairs(x, z, turn, low, count=1, width=4.0):
    """Flights of 1.7 m one behind the other; `x`, `z` is the middle of the lowest."""
    s, c = math.sin(math.radians(turn)), math.cos(math.radians(turn))
    half = 1.7 * (count - 1)
    L.ramp(x - s * half, z - c * half, width + 0.2, 3.4 * count, low, low + UP * count, turn)
    for i in range(count):
        STAIRS.append((x - s * 3.4 * i, z - c * 3.4 * i, turn, width, low + UP * i))


stairs(1, -11.4, 0, 0.0, 1, 8.0)  # court to choir hall
stairs(-21.6, -4, 270, DOWN)  # down to the graves
stairs(20.6, -8, 90, DOWN)  # court down to the garden
stairs(20.8, 6, 270, 0.0, 1)  # court to rampart
stairs(28, -2.8, 180, DOWN, 2)  # garden to rampart
stairs(55.2, 5, 270, UP, 2)  # the watchtower
stairs(18.6, -41, 270, UP)  # hall to bell court
stairs(50, -27.6, 0, UP)  # rampart to bell court
stairs(*D.at(0, -53.4), 50.19 + 180, UP)  # bridge down to the font
stairs(FX, FZ - 14.6, 0, UP)  # font to the Matron's hall
for x, z, turn, width, low in STAIRS:
    c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    for k in range(round(width / 4)):
        off = (k - (width / 4 - 1) / 2) * 4
        px, pz = x + c * off, z - s * off
        L.put("steps", px, pz, turn, 1.0, low - L.height(px, pz), keep=0)

L.drop = -4.0

# ---- floors

way = np.minimum.reduce([deck, refuges, bridge, halfway])
dry = L.h > LAKE + 0.6
L.cover(MUD, np.where(shore < 6, 0.0, 1.0))
L.wet(np.where(dry, 0.0, 1.0))
L.cover(MUD, L.mask(np.abs(shore - 1.5) - 2.5, 2))
L.cover(DIRT, L.mask(shore + 2, 4) * (road > 0.2) * smooth(L.noise(9) + 0.7))
L.cover(STRAW, L.mask(shore + 3, 4) * (road > 0.4) * smooth(L.noise(7) * 1.4 + 0.2) * 0.8)
L.cover(MOSS, L.mask(shore + 1, 4) * (road > 0.4) * smooth(L.noise(6) * 1.4 - 0.1) * 0.8)
L.cover(RUBBLE, L.mask(isle - 3.5, 1.5))
L.cover(MOSS, L.mask(isle - 3.2, 1.5) * smooth(L.noise(5) * 1.5) * 0.7)
worn = 1 - 0.5 * smooth(L.noise(4) * 1.3 - 0.35)
L.cover(COBBLES, L.mask(way - 0.4, 0.8))
L.cover(FLAGS, L.mask(way - 0.4, 0.8) * smooth(L.noise(6) * 1.6 - 0.1) * 0.85)
L.cover(COBBLES, L.mask(fore, 1.0, 0.5))
camps = np.minimum(C.rect(-8.2, 13.0, 8.0, 17.0), C.rect(8.2, 13.0, 8.0, 17.0))
L.cover(DIRT, L.mask(camps, 1.0, 0.8) * smooth(L.noise(5) * 1.5 + 0.55) * 0.95)
L.cover(MUD, L.mask(camps, 1.0) * smooth(L.noise(4) * 1.6 - 0.25) * 0.9)
L.cover(STRAW, L.mask(camps + 0.8, 0.8) * smooth(L.noise(3) * 1.6 - 0.15) * 0.8)
L.cover(FLAGS, L.mask(C.rect(0, 12.0, 3.4, 17.0), 0.3, 0.25) * 0.95)
L.cover(COBBLES, L.mask(gate, 1.0))
L.cover(DIRT, L.mask(court, 0.8))
L.cover(COBBLES, L.mask(court, 0.8) * worn)
walks = np.minimum.reduce([L.line([(-4, 13), (0, 3), (1, -11)], 5.0), L.line([(-20, -4), (0, -4.4), (19, -7.6)], 3.0), L.line([(2, 3), (19, 6)], 3.0), L.disc(3.2, 3.0, 4.4)])
L.cover(FLAGS, L.mask(np.maximum(walks, court), 0.35, 0.3) * 0.95)
L.cover(CRAZED, L.mask(hall, 0.6))
L.cover(FLAGS, L.mask(L.rect(1, -32, 6.6, 36), 0.3) * 0.95)
L.cover(FLAGS, L.mask(passage, 0.6))
L.cover(MUD, L.mask(garden, 0.8))
L.cover(MOSS, L.mask(garden, 0.8) * smooth(L.noise(6) * 1.5 + 0.1) * 0.85)
L.cover(STRAW, L.mask(garden, 0.8) * smooth(L.noise(5) * 1.5 - 0.4) * 0.8)
L.cover(CRAZED, L.mask(crypt, 0.8) * worn)
L.cover(FLAGS, L.mask(rampart, 0.6))
L.cover(FLAGS, L.mask(tower, 0.6))
L.cover(DIRT, L.mask(bells, 0.8))
L.cover(FLAGS, L.mask(bells, 0.8) * worn)
# The floor keeps the rings in which the fall of the bell went out.
for r, wide in ((5.4, 0.5), (8.3, 0.42), (10.9, 0.36), (13.1, 0.3)):
    L.cover(COBBLES, L.mask(np.maximum(np.abs(L.disc(36, -43, r)) - wide, bells + 0.4), 0.3) * 0.95)
L.cover(CRAZED, L.mask(font, 0.8))
L.cover(FLAGS, L.mask(font + 6.6, 0.4))
L.cover(CRAZED, L.mask(L.rect(FX, FZ - 14.2, 6, 5), 0.6))
L.cover(COBBLES, L.mask(landing, 0.6))
L.cover(FLAGS, L.mask(throne, 0.8))
for r, wide in ((3.0, 0.34), (7.2, 0.40), (10.3, 0.34)):  # where the choir walked around her
    L.cover(COBBLES, L.mask(np.abs(L.disc(MX, MZ - 5, r)) - wide, 0.25) * 0.95)

puddles = smooth(-L.noise(5) * 1.5 - 0.05)
# Carts wore two ruts into the causeway; the rain stands in them.
ruts = np.minimum(C.rect(-1.15, 52, 0.34, 76), C.rect(1.15, 52, 0.34, 76))
L.wet(L.mask(ruts, 0.4) * smooth(L.noise(4) * 1.4 + 0.55), 1.0)
for place, depth in ((way, 0.9), (fore, 0.75), (gate, 0.8), (court, 0.95), (hall, 0.75), (crypt, 0.8), (rampart, 0.9), (tower, 0.8), (bells, 0.95), (passage, 0.9), (font, 0.95), (landing, 0.9)):
    L.wet(L.mask(place + 0.2, 0.8) * puddles, depth)
L.wet(L.mask(garden + 1, 2) * smooth(L.noise(6, seed=5) * 1.5 + 0.35), 0.85)
L.wet(L.mask(pond + 0.1, 0.5))
L.burn(L.mask(pond + 0.1, 0.5))  # soot in the water: black, nobody sees the ground
L.wet(L.mask(road - 1.8, 1.5) * smooth(-L.noise(5) * 1.5 + 0.05) * (shore < -1), 0.9)


def each(piece, spots, frame=None):
    """The same piece at several places: (x, z), (x, z, turn) or (x, z, turn, size)."""
    for spot in spots:
        (frame or L).put(piece, *spot)


def candles(spots, frame=None):
    each("candle_floor", [(x, z, R.uniform(0, 360)) for x, z in spots], frame)


def few(spots, frame=None):
    """A handful of candles without a light of their own: (x, z) or (x, z, height above the ground)."""
    for x, z, *y in spots:
        (frame or L).put("candle_few", x, z, R.uniform(0, 360), 1.0, *y, keep=0)


# ---- the shore

C.put("plinth", -5.2, 90.4, 10, 1.05)
C.put("saint", -5.2, 90.4, 8, 1.2, 1.10 * 1.05, keep=0)
candles([(-4.2, 91.6), (-6.3, 91.9), (-3.9, 90.0)], C)
few([(-5.4, 92.3), (-4.6, 90.9, 0.2), (-5.8, 91.0, 0.2), (-3.3, 91.0), (-7.0, 91.0), (4.6, 89.6), (6.8, 89.8)], C)
C.put("bell_line_2", 0, 88.2, 0)
C.put("bell_line_1", -7.6, 94.4, 24)
C.put("bell_frame_1", 5.6, 90.4, -14)
C.put("lamp_post", 3.5, 88.9, 200)
C.put("signpost", 3.9, 95.6, 10)
each("boat_1", [(9.6, 97.0, 65), (12.4, 78.5, 150, 1.0, 0.0)], C)
each("boat_2", [(-12.5, 94.5, 118)], C)
each("mooring", [(10.4, 80.4, 10), (14.6, 81.8, 60), (-9.6, 82.6, 200), (-10.8, 78.0, 90)], C)
each("tree_2", [(-9.4, 98.2, 30, 1.1)], C)
each("tree_4", [(10.4, 102.4, 200, 1.0)], C)
each("tree_3", [(-13.8, 89.6, 40, 0.9)], C)
each("bell_fallen", [(-2.9, 97.4, 60)], C)
C.anchor("spawn", 0, 93, 180)
L.anchor("out_south", -82.1, 104.0, 334)
C.anchor("out_east", 27, 98.3, 80)
C.anchor("ravens_shore", -9.6, 90.8)
L.zone("shore", *C.at(0, 104), 52, 44)

# ---- the causeway

e = 3.5 - EDGE
C.wall(e, 86, e, 71.4, [EVEN, EVEN, HANG, TORN])
C.wall(e, 65.6, e, 62.4, [TORN])
C.wall(-e, 62.4, -e, 86, [HANG, EVEN, TORN, EVEN, HANG, EVEN])
C.wall(e, 53.6, e, 39.4, [EVEN, TORN, HANG, EVEN])
C.wall(-e, 49.4, -e, 53.6, [EVEN])
C.wall(-e, 39.4, -e, 43.6, [TORN])
C.wall(e, 30.6, e, 22.2, [EVEN, HANG])
C.wall(-e, 22.2, -e, 30.6, [EVEN, EVEN])
for z, kinds in ((58, [HANG, EVEN, EVEN, TORN]), (35, [EVEN, TORN, HANG, EVEN])):
    C.wall(7.5 - EDGE, z + 4, 7.5 - EDGE, z - 4, kinds[:2])
    C.wall(-7.5 + EDGE, z - 4, -7.5 + EDGE, z + 4, kinds[2:])
    for s in (-1, 1):
        near, far = z + 4 - EDGE, z - 4 + EDGE
        C.wall(*((3.5, near, 7.5, near) if s > 0 else (-7.5, near, -3.5, near)), [EVEN if s * (z - 40) > 0 else TORN])
        C.wall(*((7.5, far, 3.5, far) if s > 0 else (-3.5, far, -7.5, far)), [EVEN])
for (x, z, w, d), s in zip(HOLES, (1, -1)):
    C.put("span_torn", s * 2.1, z - d / 2 - EDGE, 0)
    C.put("span_torn", s * 2.1, z + d / 2 + EDGE, 180)
    C.put("span_torn", x - s * (w / 2 + EDGE), z, s * 90, 1.15)
for x, z, turn, kind in ((6.1, 84, 90, 1), (-6.1, 84, 270, 1), (6.1, 66.6, 90, 2), (-6.1, 47, 270, 1), (6.1, 42.6, 90, 1), (-6.1, 27, 270, 2)):
    C.put(f"belfry_{kind}", x, z, turn)
# The three who were bound, each at a post with their lantern.
each("mooring_2", [(-2.5, 75.4, 200), (2.6, 49.8, 20), (-2.5, 28.0, 200)], C)
each("lamp_post", [(-2.4, 78.2, 180), (2.4, 52.6, 0), (-2.4, 25.6, 180)], C)
C.anchor("watchman_1", -1.8, 76, 60)
C.anchor("watchman_2", 1.8, 50.4, 300)
C.anchor("watchman_3", -1.8, 28.6, 60)
# Where the pilgrims rested they prayed.
C.put("bell_line_1", 6.6, 56.4, 90)
C.put("bell_line_1", -6.6, 34.6, 90)
C.put("bell_wheel_1", 6.4, 37.6, 220)
few([(-5.0, 55.4, 0.1), (-3.9, 55.7), (-6.2, 56.7), (4.7, 33.0), (5.0, 35.2), (-2.4, 72.9), (2.5, 48.2), (-2.5, 30.0)], C)
C.put("singer_broken_1", -5.4, 56.0, 12)
candles([(-4.3, 56.9), (-5.9, 57.5), (-4.9, 58.0)], C)
C.put("bell_frame_2", 5.3, 57.4, -30)
C.put("rubble_3", 5.6, 60.4, 170)
C.put("singer_3", 5.4, 33.2, -20)
candles([(4.5, 34.4), (6.0, 34.8), (4.2, 33.2)], C)
C.put("bell_fallen_1", -5.2, 36.4, 40)
C.put("stores_1", -5.8, 33.2, 200)
C.put("sacks_1", -4.5, 32.4, 30)
C.put("rubble_2", 2.2, 82.0, 70)
C.put("blocks_1", 1.7, 63.8, 30)
C.put("rubble_4", -2.3, 66.4)
C.put("blocks_2", -1.6, 41.4, 80)
C.put("rubble_4", 2.3, 45.4)
C.put("great_chain_1", 1.0, 88.6, 20)
C.pack("road_a", 0, 58, ["thrall", "thrall", "thrall", "choiracolyte"], 2.8)
C.pack("road_b", 0, 35, ["thrall", "thrall", "thrall", "hollowstalker", "hollowstalker", "choiracolyte"], 3.2)
for k in range(8):
    L.zone("causeway", *C.at(0, 32 + k * 7.5), 14, 14)
# What the water left: roofs, a steeple, posts of a landing stage.
C.put("drowned_house_1", -16.5, 65, 24)
C.put("drowned_house_2", 15.5, 48, -38)
C.put("drowned_house_3", 17.5, 71, 12)
C.put("drowned_spire_2", -17.5, 43, 15)
each("mooring", [(-10.4, 69.5, 20), (-9.4, 63.2, 80), (10.2, 60.8, 130), (9.8, 54.6, 0)], C)
C.put("boat_2", 10.4, 64.0, 70, 1.0, 0.1)
each("crag", [(-11.5, 53.0, 30, 0.6, -1.2), (12.0, 38.0, 200, 0.7, -1.0), (-13.5, 33.0, 120, 0.6, -1.3), (14, 88, 40, 0.7, -1.2), (-15, 82, 200, 0.7, -1.4)], C)

# ---- the pilgrims before the gate

C.wall(-12.5 + EDGE, 4.6, -12.5 + EDGE, 22.3, [EVEN, TORN, EVEN, HANG])
C.wall(12.5 - EDGE, 22.3, 12.5 - EDGE, 4.6, [EVEN, HANG, EVEN, TORN])
C.wall(-12.5, 22.3 - EDGE, -3.5, 22.3 - EDGE, [EVEN, TORN], bay=4.5)
C.wall(3.5, 22.3 - EDGE, 12.5, 22.3 - EDGE, [EVEN, HANG], bay=4.5)
# West of the way they sleep around a fire.
C.put("campfire", -6.6, 13.4)
C.put("pot", -6.6, 13.4, 20)
C.put("log_1", -4.9, 14.6, 60, 0.7)
C.put("log_1", -8.2, 15.2, -36, 0.7)
C.put("bench", -8.8, 12.6, 60)
C.put("tent", -10.0, 17.6, 96)
C.put("bedroll_2", -10.0, 17.6, 96)
C.put("bedroll_2", -5.6, 17.6, 20)
C.put("sacks_2", -5.0, 11.2, 10)
C.put("sacks_1", -4.4, 19.4, 160)
C.put("bell_line_1", -3.8, 15.4, 90)
C.put("banner_1", -8.9, 10.4, 12)
C.put("bench", -4.6, 17.0, 96)
C.put("stores_2", -11.0, 13.0, 70)
C.put("log_2", -10.6, 20.6, 10, 0.8)
few([(-2.3, 6.2)], C)
# East of it they trade.
C.put("bell_line_1", 3.8, 14.2, 90)
C.put("banner_2", 4.8, 9.4, 0)
C.put("awning", 10.0, 7.4, 330, 1.1)
C.put("boat_1", 10.2, 21.0, 84, 0.8)
C.put("sacks_1", 5.6, 12.2, 60)
C.put("bench", 8.6, 14.6, 10)
C.put("goods", 7.6, 12.6, 140)
C.put("goods", 9.8, 7.0, 20, 0.9)
C.anchor("ravens_camp", 9.4, 20.2)
few([(3.0, 6.6), (5.4, 5.6), (6.8, 5.6), (5.8, 18.6), (7.4, 9.8, 0.97)], C)
C.put("cart", 7.4, 5.6, 250)
C.put("table", 6.4, 9.6, 0)
C.put("rack", 10.8, 13.6, 290)
C.put("lamp_post", 4.4, 8.2, 60)
C.put("candle_floor_2", 6.0, 9.6, 10, 0.7, 0.95, keep=0)
C.put("well", 7.2, 17.2)
C.put("lamp_post", 5.0, 19.2, 30)
C.put("stores_1", 10.4, 19.4, 40)
C.put("rubble_1", 11.0, 16.4, 80)
C.put("stakes", -2.6, 24.6, 10)
C.put("stakes", 2.9, 26.4, -14)
# The bell broke the gate when it fell, and stands where it came to rest: beside the way and no
# larger than the picture of somebody who walks there. The candles they brought fill its wound.
C.put("bell_gate", -5.6, 6.6, 50, 0.62)
C.put("bell_crater_1", -5.6, 6.6, 50, 0.7)
C.put("great_chain_1", -3.4, 2.4, 40, 0.8)
C.put("candle_bank_1", -5.2, 10.0, 24)
C.put("candle_bank_2", 4.5, 4.4, -20)
candles([(-2.6, 7.7), (-2.5, 6.4), (-2.9, 5.1), (-5.0, 7.0), (-5.9, 6.1), (-5.5, 7.5), (-2.8, 4.0), (3.0, 5.2), (3.4, 3.4)], C)
C.anchor("well", 7.2, 17.2)
C.anchor("merchant", 7.0, 8.2)
C.anchor("captain", -2.6, 8.6, 20)
L.zone("gate", *C.at(0, 10), 30, 30)

# ---- the gate

C.put("gate_tower", -7.9, 0, 0)
C.put("gate_tower", 7.9, 0, 180)
C.wall(11.2, 0, 20, 0, ["rampart"], bay=4.4)
C.wall(-20, 0, -11.2, 0, ["rampart"], bay=4.4)
C.put("bell_crater_1", 0, 0, 0, 1.12, keep=3)
C.put("bell_shard", 4.6, 6.4, 25)
C.put("portcullis", 0, 3.0)
candles([(2.2, 0.7), (2.6, -1.0), (1.7, 2.2), (-2.0, -2.2), (2.2, -2.4)], C)
few([(-2.7, 1.9), (-2.8, 1.0), (2.9, 1.9), (-1.6, -3.4), (1.6, -3.6), (-2.7, 3.2), (2.8, 3.2)], C)
C.anchor("bell_gate", -3.0, 4.6)

# ---- the court of bells

for x, piece in ((-11.6, "bell_wall_1"), (-6.8, "wall_window_1"), (8.8, "wall_window_2"), (13.4, "bell_wall_2")):
    L.put(piece, x, -13.6, 0, 1.08)
L.put("wall_ruined_2", -16.4, -13.6, 0, 1.08)
L.put("wall_fall_1", 17.4, -13.6, 0, 0.9)
for x in (-4.0, 6.0):
    L.put("wall_block", x, -13.6, 0, 1.1)
L.put("pinnacle", 6.0, -13.6, 0, 1.15, 6.0, keep=0)
for x in (-9.2, 11.1):
    L.put("buttress", x, -13.2, 0)
L.wall(19, -5.0, 19, 3.6, ["bell_wall", "wall_window_ruined"], bay=4.3)
L.wall(19, 8.4, 19, 14, ["wall_ruined"], bay=5.4)
L.put("wall_short", 19, -11.9, 90)
each("wall_block", [(19, -10.4), (19, -5.4), (19, 3.8), (19, 8.4), (19, -13.6)])
L.wall(-20, -13.6, -20, -6.4, ["wall_fall_2", "wall_low"], bay=3.6)
L.wall(-20, -1.6, -20, 3.4, ["wall_low"], bay=5)
L.wall(5, 24.2, 19, 14, ["wall_low", "wall_low", None, "wall_low"])
for x in (-3.35, 5.35):
    L.put("step_cheek", x, -11.4, 0)
L.put("candle_tree", -4.6, -8.6)
L.put("candle_tree", 6.6, -8.6)
candles([(-3.6, -8.4), (5.5, -8.2), (-5.6, -9.4), (7.5, -9.6)])
# The bells were brought down one by one, and none was taken away.
each("bell_frame", [(-11.4, -6.4, 322), (-14.6, 0.4, 296), (8.6, -4.2, 318), (13.8, -8.2, 330), (8.8, 5.0, 342), (15.2, 1.0, 290), (5.4, 13.4, 328), (12.6, 11.2, 310)])
each("bell_fallen", [(-7.8, -9.4, 20), (-16.6, -8.8, 200), (12.0, -1.2, 80), (11.6, 7.2, 140), (1.2, 17.6, 40)])
# The last one stands on the cart that was to take it away.
L.put("cart", -9.4, 2.4, 152)
L.put("bell_fallen_1", -9.4, 2.4, 73, 0.66, 0.76, keep=0)
L.put("bell_wheel_1", -13.6, -12.6, 8)
L.put("bell_wheel_1", 18.0, -8.4, 270)
L.put("bell_wheel_2", 7.0, 9.6, 30)
L.put("bell_line_1", -8.6, 6.8, 50)
L.put("bell_line_1", 14.8, -12.0, 340)
few([(-2.2, -9.6), (4.3, -9.7), (-1.4, -10.4), (3.4, -10.6), (3.9, 1.6, 0.27), (2.4, 1.8, 0.27), (3.4, 4.7), (1.4, 2.4), (-11.4, -5.0), (8.8, -2.9)])
L.put("dais", 3.2, 3.0, 0, 0.72)
L.put("obelisk", 3.2, 3.0, SEEN, 1.3, 0.26, keep=0)
candles([(2.2, 4.6), (4.6, 4.2), (1.9, 3.4)])
L.put("great_chain_1", -2.6, 6.8, 40)
L.put("great_chain_1", 10.6, 1.4, 120)
each("log_2", [(15.6, 12.6, 40), (-15.4, -4.6, 100)])
L.put("rubble_1", 16.6, -11.4, 200)
L.put("rubble_3", -17.8, 1.4, 80)
L.put("rubble_2", 9.6, 17.6, 10)
L.anchor("ravens_court", -13.0, -3.4)
L.pack("court", -4, -3, ["cantor", "thrall", "thrall", "thrall", "thrall", "choiracolyte", "choiracolyte"], 4.4)
L.zone("court", 0, 2, 40, 32)

# ---- the graves of the ringers

L.wall(-47, -19.2, -23, -19.2, ["wall", "wall_ruined", "wall", "wall", "wall_ruined", "wall"])
L.wall(-46.2, -18.2, -24.6, -18.2, ["burial", "burial", "burial", "burial", "burial"], bay=4.3)
L.wall(-22.8, -19.2, -22.8, -6.4, "wall", bay=4.27)
L.wall(-23.8, -17.2, -23.8, -7.0, ["burial", "burial", "burial"], bay=3.4)
L.wall(-22.8, -1.6, -22.8, 3, "wall_ruined", bay=4.6)
each("wall_block", [(-22.8, -6.2), (-22.8, -1.8)])
L.wall(-47, 3, -47, -19, ["wall_low", "wall_fall_1", "wall_low", "wall_low", "wall_low", "wall_ruined"], bay=3.67)
L.wall(-47, 3, -23, 3, ["wall_low", "wall_low", None, "wall_low", "wall_low", "wall_fall_2"])
L.put("roof_crypt", -35, -8)
each("pier", [(-41.2, -12.2, 0, 0.62), (-29.4, -12.2, 0, 0.62), (-29.4, -2.6, 0, 0.62)])
L.put("pier_broken_1", -41.2, -2.6, 0, 0.62)
each("tomb", [(-44.4, -4.4, 90), (-44.2, -9.6, 86), (-33.2, 0.6, 4), (-26.2, -0.2, 88)])
# Under the eye of the vault lie the bells they could no longer ring.
L.put("bell_fallen_1", -35.6, -7.4, 30, 1.15)
L.put("bell_fallen_2", -34.2, -6.2, 250, 0.9)
L.put("bone_heap", -36.8, -5.6, 40)
L.put("bone_heap", -43.6, -15.6, 200, 0.9)
each("bell_rope", [(-37.9, -9.6), (-33.0, -8.8), (-32.2, -4.6), (-38.6, -3.8)])
candles([(-36.8, -8.8), (-34.0, -7.8), (-28.4, -15.8), (-38.4, -16.4), (-33.4, -16.4), (-25.6, -12.4), (-44.8, -12.0)])
L.put("candle_bank_1", -42.4, -15.6, 40)
candles([(-31.4, -1.0), (-25.0, -2.4), (-24.8, -9.0), (-45.0, -6.6)])
L.put("chest", -43.4, -7.0, 66)
L.anchor("ossuary_chest", -43.4, -7.0, 66)
L.put("lectern", -30.6, -15.8, 340)
L.anchor("lore_1", -30.6, -15.8, 340)
L.pack("ossuary", -36, -9.5, ["reaver", "thrall", "thrall", "hollowstalker", "hollowstalker", "hollowstalker"], 3.6)
L.zone("crypt", -35, -8, 25, 23)

# ---- the drowned garden

L.put("shrine", 34, -14, SEEN)
L.anchor("shrine_garden", 34, -14, SEEN)
candles([(32.6, -13.4), (35.2, -12.8), (33.4, -15.4)])
L.put("rift_shards", 40.4, -20.6)
L.anchor("rift", 40.4, -20.6)
L.put("tree_2", 27.0, -14.2, 30, 1.25)
L.put("tree_1", 38.8, -7.6, 200, 1.15)
L.put("tree_4", 22.6, -21.8, 80, 1.1)
L.put("tree_3", 42.6, -3.2, 160, 1.0)
each("roots", [(28.2, -11.6, 40), (37.2, -10.0, 200), (24.0, -19.6, 90)])
# A saint's face looks up out of the black water.
L.put("fallen_head", 25.0, -17.8, 20, 1.7, y=-0.25)
L.put("mourner", 41.8, -13.2, 296, 1.35)
candles([(40.8, -12.4), (43.2, -14.4)])
each("candle_drift", [(39.8, -15.4, 20), (27.4, -16.4, 200), (34.6, -5.2, 90)])
each("candle_float", [(38.4, -16.6, 0), (40.8, -16.4, 120), (22.6, -18.4, 40), (27.9, -18.6, 160), (29.8, -18.8, 250), (33.0, -6.4, 10), (36.6, -4.0, 80), (25.0, -15.4, 300)])
L.put("boat_1", 21.8, -15.2, 70)
L.put("bell_line_1", 31.0, -16.8, 330)
L.put("bell_line_1", 37.4, -12.0, 300)
few([(33.0, -12.4), (34.6, -12.2), (41.0, -13.8), (31.0, -19.4), (36.2, -21.6)])
each("grave", [(31.0, -20.2, 10), (28.8, -21.4, -6), (33.4, -21.0, 4), (36.2, -22.4, 12), (26.2, -22.8, -10), (31.8, -23.8, 3)])
L.wall(18, 1.8, 25.6, 1.8, ["wall_window", "wall"], bay=3.8, y=-1.7)
L.wall(30.4, 1.8, 45.6, 1.8, ["wall", "wall_window", "wall", "wall_window"], bay=3.8, y=-1.7)
L.wall(18.0, -25.6, 44, -25.6, ["wall_ruined", "wall_low", "wall_window_ruined", "wall_ruined", "wall_fall_1", "wall_low"], bay=4.33)
L.wall(45.8, -25, 45.8, 1, ["wall", "wall_window", "wall", "wall", "wall_window", "wall"], bay=4.33, y=-0.6)
L.wall(17.8, -10.6, 17.8, -25.6, ["wall_ruined", "wall_low", "wall_low", "wall_low"], bay=3.75)
L.anchor("ravens_graves", 30.6, -22.2)
L.pack("garden", 32, -10, ["choiracolyte", "choiracolyte", "choiracolyte", "hollowstalker", "hollowstalker", "hollowstalker"], 4.4)
L.zone("garden", 31, -12.5, 27, 27)

# ---- the rampart

L.wall(53.6, -28.4, 53.6, 1.4, ["rampart"], bay=4.26)
L.wall(24, 9.4, 53.4, 9.4, "parapet", bay=4.2)
L.wall(46.6, -26.6, 46.6, 2.4, "parapet", bay=4.14)
L.wall(30.4, 2.7, 46.4, 2.7, "parapet")
L.wall(20.4, 2.7, 25.6, 2.7, "parapet", bay=2.6)
each("bell_frame", [(36.0, 4.4, 330), (51.6, -8.6, 280)])
# Two great bows were to hold the lake; nobody was left to draw them.
L.put("ballista_1", 50.8, 6.6, 50)
L.put("ballista_2", 28.8, 7.0, 20)
each("banner", [(52.8, -4.6, 270), (52.8, -14.6, 270), (34.4, 9.0, 0)])
each("bell_fallen", [(43.4, 8.0, 100), (48.4, -16.8, 30)])
each("stores_2", [(33.4, 8.2, 20), (52.0, -2.8, 100)])
each("stakes", [(39.4, 4.0, 90), (49.4, -12.6, 10)])
each("lamp_post", [(31.0, 3.6, 0), (52.4, 1.2, 270), (47.6, -21.0, 90), (52.5, -12.0, 270)])
candles([(52.4, -16.4), (43.8, 3.6)])
few([(52.7, -15.6), (51.9, -17.0), (52.6, -9.8), (50.9, -8.0), (36.4, 5.4), (34.6, 3.5)])
L.put("rubble_1", 45.0, 4.2, 30)
L.put("rubble_3", 51.6, -19.4, 88)
L.put("great_chain_2", 52.0, -23.6, 60)
L.pack("rampart", 41, 6, ["reaver", "thrall", "thrall", "thrall", "choiracolyte", "choiracolyte"], 3.6)
# The lookout's post.
L.wall(60.6, 1.3, 68.0, 1.3, "parapet", bay=3.7)
L.wall(68.0, 1.3, 68.0, 8.7, "parapet", bay=3.7)
L.wall(68.0, 8.7, 60.6, 8.7, "parapet", bay=3.7)
L.put("bell_frame_1", 66.2, 3.2, SEEN)
L.put("lectern", 63.6, 3.0, SEEN)
L.anchor("lore_2", 63.6, 3.0, SEEN)
L.put("lamp_post", 67.0, 7.4, 180)
L.anchor("lookout_chest", 65.2, 6.9, SEEN)
L.put("bedroll_1", 63.0, 7.2, 90)
L.put("stores_1", 61.8, 2.4, 40)
candles([(64.6, 2.4), (65.2, 5.0)])
L.zone("rampart", 46, -4, 54, 36)
L.put("drowned_house_1", 78.0, -6.0, 60)
L.put("drowned_house_3", 72.0, -18.0, 130)
L.put("boat_2", 74.0, 2.0, 40, 1.0, 0.1)

# ---- the choir hall

L.wall(13.4, -38, 13.4, -13.6, ["wall_niche", "wall_window", "wall_niche", "wall_window", "wall_niche", "wall_window"], bay=4.07)
L.wall(13.4, -50.4, 13.4, -44, ["wall_niche", "wall_window"], bay=3.2)
L.wall(-11.4, -50.4, 13.4, -50.4, ["wall_window", "wall_window", "wall_window", "wall_window", "wall_window", "wall_window"], bay=4.13)
L.wall(-11.4, -50.4, -11.4, -14, ["wall_ruined", "wall_low", "wall_low", None, "wall_low", "wall_low", "wall_low", "wall_low", "wall_fall_1"], bay=4.04)
each("wall_block", [(13.4, -50.4), (13.4, -44.0), (13.4, -38.0), (-11.4, -50.4)])
L.put("roof_choir", 1, -32)
L.wall(-11, -48.9, -3, -48.9, "gallery")
L.wall(5, -48.9, 13, -48.9, "gallery")
for x in (-9.6, -7.4, -4.6, 6.6, 9.4, 11.6):
    L.put("singer", x, -49.3, 0, 0.95, 3.24, keep=0)
for i in range(4):
    z = -17.4 - i * 6.2
    for k in range(3):
        for x, turn in ((-3.9, 90), (-5.7, 90), (5.9, 270), (7.7, 270)):
            back = abs(x - 1) > 6
            if back and k == 1 and i % 2:
                continue
            fallen = (i, k, x) in ((1, 2, -3.9), (2, 0, 5.9), (3, 1, -5.7))
            L.put("singer_broken" if fallen else "singer", x, z - k * 1.4 - 0.7 * back, turn)
    candles([(-2.7, z + 0.4), (-2.6, z - 1.2), (-2.8, z - 2.7), (4.7, z + 0.2), (4.6, z - 1.5), (4.8, z - 3.0)])
for z in (-21.7, -29.9, -36.0):
    L.put("candle_bank", 12.0, z - 0.1, 270)
for z in (-17.8, -25.9, -34.0):
    L.put("stall", 12.75, z, 270)
L.put("crown_fallen", 1.2, -28.6, 30)
each("bell_rope", [(-9.2, -16.0), (-8.0, -15.4), (-8.6, -17.2), (9.8, -41.6), (-7.6, -41.2)])
AZ = -45.4  # the altar; feet have room between its candle banks and the galleries behind
L.put("dais", 1, AZ, 0, 0.9)
L.put("plinth", 1, AZ, 0, 1.0, 0.32)
L.anchor("seal_choir", 1, AZ, 0)
L.put("candle_bank_1", -2.4, AZ - 0.6, 20)
L.put("candle_bank_2", 4.4, AZ - 0.6, 340)
L.put("candle_tree", -1.2, AZ + 2.2)
L.put("candle_tree", 3.2, AZ + 2.2)
candles([(-0.6, AZ + 1.4), (2.8, AZ + 1.2), (-3.6, AZ + 0.8), (5.6, AZ + 0.8), (-5.4, AZ - 0.4), (7.4, AZ - 0.2)])
L.put("lectern", -8.8, -27.0, 330)
L.anchor("lore_0", -8.8, -27.0, 330)
candles([(-9.8, -26.4), (-8.0, -28.2)])
L.put("rubble_1", -9.6, -22.6, 90)
L.put("rubble_2", 9.6, -22.4, 40)
L.put("rubble_3", -9.8, -36.2, 88)
L.put("bell_fallen_2", 9.4, -38.6, 40)
L.put("great_chain_1", 0.4, -21.4, 60)
L.pack("choir_a", 1, -24, ["cantor", "thrall", "thrall", "thrall", "thrall", "choiracolyte", "choiracolyte"], 4.4)
L.pack("choir_b", 1, -40, ["reaver", "reaver", "thrall", "thrall", "thrall", "cantor", "choiracolyte"], 4.4)
L.zone("choir", 1, -32, 26, 38)

# ---- the cloister passage

L.wall(14.2, -44.4, 23, -44.4, ["wall_window", "wall"], bay=4.4)
L.wall(14.2, -37.6, 23, -37.6, ["wall_low", None], bay=4.4)
L.put("well", 15.0, -42.4, 0, 0.9)
L.anchor("well_passage", 15.0, -42.4)
candles([(16.2, -43.2), (14.4, -40.8)])
L.zone("choir", 18.6, -41, 9, 6)

# ---- the bell court

ring = lambda angle, radius: (38 + radius * math.cos(math.radians(angle)), -42 - radius * math.sin(math.radians(angle)))
for k in range(24):
    angle = k * 15 + 7.5
    if abs(angle - 180) < 14 or abs(angle - 310) < 14 or abs(angle - 140) < 12:
        continue
    tall = angle < 125 or angle > 325
    piece = ["bell_wall", "wall_window", "bell_wall", "wall_ruined"][k % 4] if tall else ["wall_low", "wall_low", "wall_ruined", "wall_low"][k % 4] if angle > 200 else "wall_fall"
    L.put(piece, *ring(angle, 15), (angle + 270) % 360, 0.98)
    if tall:
        L.put("wall_block", *ring(angle + 7.5, 15.2), angle + 97.5, 0.9)
L.put("gate_tower", *ring(47, 18.6), 200)
L.put("bell_great", 36, -43, 330)
L.put("bell_crater_2", 36, -43, 100, 1.05, keep=3)
L.put("bell_wheel_1", *ring(62, 13.2), 332)
L.put("bell_wheel_1", *ring(352, 13.2), 262)
L.put("bell_wheel_2", *ring(120, 11.4), 0)
few([(33.4, -41.4), (37.4, -39.6), (34.2, -38.6), (39.4, -41.6), (35.4, -39.6), ring(58, 11.6), ring(47, 12.2), ring(94, 11.6)])
candles([(34.9, -39.7), (36.8, -39.2), (33.6, -40.4), (37.6, -40.6), (35.6, -41.0)])
# Whoever strikes the bell stands beside its mouth, where they do not hide behind it.
L.anchor("great_bell", 40.3, -40.6, SEEN)
L.anchor("ravens_bells", *ring(80, 9.8))
L.anchor("vesper", 42, -50, SEEN)
L.anchor("seal_bell", 34.4, -37.4, SEEN)
each("bell_rope", [ring(a, r) for a, r in ((15, 8.5), (40, 9.5), (62, 7.6), (88, 9.6), (110, 8.4), (350, 9.4), (330, 7.2), (75, 11.2))])
each("log_2", [(*ring(70, 11.8), 40), (*ring(18, 11.6), 110), (*ring(240, 11.5), 200)])
each("bell_fallen", [(*ring(84, 12.2), 30), (*ring(30, 12.0), 120), (*ring(215, 11.8), 200), (*ring(285, 11.6), 320)])
each("candle_tree", [ring(55, 12.4), ring(98, 12.4), ring(4, 12.4)])
candles([ring(50, 11.8), ring(102, 11.8), ring(9, 11.8), ring(262, 12.0), ring(268, 11.2)])
L.put("rubble_1", *ring(25, 12.6), 200)
L.put("rubble_1", *ring(232, 12.4), 40)
L.put("great_chain_1", *ring(250, 7.5), 70)
L.put("great_chain_1", *ring(95, 6.4), 10)
L.pack("bells", 40, -36, ["cantor", "thrall", "thrall", "thrall", "thrall", "hollowstalker", "hollowstalker", "choiracolyte"], 5)
L.zone("bell_court", 38, -42, 32, 32)

# ---- the bridge of the drowned

e = 2.7 - EDGE
D.wall(e, -15, e, -28, [EVEN, HANG, EVEN])
D.wall(e, -36, e, -45, [HANG, TORN])
D.wall(-e, -28, -e, -15, [HANG, EVEN, TORN])
D.wall(-e, -45, -e, -36, [EVEN, HANG])
D.wall(5.7 - EDGE, -28, 5.7 - EDGE, -36, [EVEN, EVEN])
D.wall(-5.7 + EDGE, -36, -5.7 + EDGE, -28, [EVEN, HANG])
for s in (-1, 1):
    near, far = -28 - EDGE, -36 + EDGE
    D.wall(*((2.7, near, 5.7, near) if s > 0 else (-5.7, near, -2.7, near)), [EVEN], bay=3.0)
    D.wall(*((5.7, far, 2.7, far) if s > 0 else (-2.7, far, -5.7, far)), [EVEN], bay=3.0)
D.wall(3.5 - EDGE, -45, 3.5 - EDGE, -51.6, [EVEN, EVEN], bay=3.3)
D.wall(-3.5 + EDGE, -51.6, -3.5 + EDGE, -45, [EVEN, EVEN], bay=3.3)
D.put("belfry_1", 8.0, -29.4, 90)
D.put("belfry_2", 5.6, -18.6, 90)
D.put("belfry_2", 5.6, -41.4, 90)
D.put("great_chain_2", 4.4, -34.6, 40)
D.put("plinth", 4.2, -31.8, 270, 0.85)
D.put("saint", 4.2, -31.8, 270, 1.15, 1.10 * 0.85, keep=0)
candles([(3.4, -30.6), (3.2, -32.8)], D)
D.put("bell_line_2", 0, -25.6, 0, 0.78)
few([(1.9, -17.4), (2.1, -24.4), (-1.9, -24.6), (2.0, -39.8), (1.6, -46.8)], D)
D.put("lamp_post", 1.9, -22.0, 0)
D.put("lamp_post", 1.9, -43.4, 0)
D.put("rubble_4", -1.7, -26.0)
D.put("blocks_1", 1.0, -38.6, 40)
D.put("well", 2.0, -48.6, 0, 0.9)
D.anchor("well_landing", 2.0, -48.6, 270)
D.pack("bridge_a", 0, -24, ["thrall", "thrall", "thrall", "hollowstalker", "choiracolyte"], 2.4)
D.pack("bridge_b", 0, -41, ["reaver", "hollowstalker", "hollowstalker", "hollowstalker", "choiracolyte"], 2.4)
for k in range(5):
    L.zone("drowned", *D.at(0, -19 - k * 8), 12, 12)
# The town below.
D.put("drowned_spire_1", 17.5, -36.5, 20)
D.anchor("sight_steeple", 9.0, -32.0)
D.put("drowned_house_1", 14.5, -21.0, 30)
D.put("drowned_spire_2", 9.6, -12.6, 70, 1.0, 0.6)
D.put("drowned_house_2", 25.0, -29.0, 100)
D.put("drowned_house_3", 14.0, -48.0, -24)
D.put("drowned_house_2", 27.0, -44.0, 10)
D.put("boat_1", 10.5, -40.0, 200)
D.put("boat_2", 21.0, -24.0, 40, 1.0, 0.1)
each("mooring", [(9.6, -26.6, 0), (10.4, -44.6, 80), (20.0, -42.0, 30)], D)
each("crag", [(-9.0, -24.0, 30, 0.7, -1.2), (-8.6, -41.0, 200, 0.8, -1.3), (31.0, -36.0, 90, 0.8, -1.2)], D)

# ---- the soul font

ring = lambda angle, radius: (FX + radius * math.cos(math.radians(angle)), FZ - radius * math.sin(math.radians(angle)))
for angle, piece in ((8.7, "pier"), (41.3, "pier"), (74, "pier"), (106, "pier"), (145.6, "pier_broken_1"), (185.2, "pier_broken_3"), (224.8, "pier_broken_2"), (264.4, "pier_stump_1"), (296, "pier_broken_3"), (344, "pier_broken_1")):
    L.put(piece, *ring(angle, 9.6), -angle, 0.8)
for k in range(20):
    angle = k * 18 + 9
    if abs(angle - 90) < 16 or abs(angle - 320) < 16:
        continue
    tall = angle < 150 or angle > 335
    L.put(["wall_window", "wall_niche"][k % 2] if tall else ["wall_low", "wall_low", "wall_fall"][k % 3], *ring(angle, 12.4), (angle + 270) % 360, 0.98)
    if tall:
        L.put("wall_block", *ring(angle + 9, 12.6), angle + 99, 0.85)
L.put("font_basin", FX, FZ)
# They stand around it and sing it full; their shadows run out to the walls.
for angle, piece in ((22, "singer_1"), (56, "singer_3"), (126, "singer_2"), (160, "singer_1"), (206, "singer_broken_1"), (252, "singer_3")):
    L.put(piece, *ring(angle, 6.7), angle - 90)
L.anchor("font", FX, FZ, 0)
L.anchor("seal_font", FX, FZ, 0)
each("bell_fallen", [(*ring(200, 10.6), 40), (*ring(350, 10.8), 310)])
each("candle_tree", [ring(76, 11.4), ring(104, 11.4)])
candles([ring(72, 11.0), ring(108, 11.0), ring(82, 10.6)])
few([ring(98, 10.4), ring(66, 11.2), ring(118, 8.4), ring(112, 8.6), ring(22, 5.6), ring(56, 5.7), ring(126, 5.6), ring(160, 5.7), ring(252, 5.6)])
L.put("lectern", *ring(112, 7.6), 330)
L.anchor("lore_3", *ring(112, 7.6), 330)
L.put("rubble_1", *ring(160, 10.6), 60)
L.put("rubble_3", *ring(240, 10.8), 150)
L.zone("font", FX, FZ, 27, 27)

# ---- the Matron's hall

L.wall(MX + 18, MZ - 18.6, MX + 18, MZ + 23.6, ["wall_niche", "wall_window"], bay=4.22)
L.wall(MX - 18, MZ - 18.6, MX - 7, MZ - 18.6, ["wall_window", "wall", "wall_window"], bay=3.67)
L.wall(MX + 7, MZ - 18.6, MX + 18, MZ - 18.6, ["wall_window", "wall", "wall_window"], bay=3.67)
L.put("rose_wall", MX, MZ - 18.6)
L.put("roof_hall", MX, MZ + 2)
L.wall(MX - 18, MZ + 23.6, MX - 18, MZ - 18.6, ["wall_low", "wall_low", None, "wall_ruined", "wall_low", None, "wall_low", "wall_fall_1", "wall_low", "wall_ruined"], bay=4.22)
L.wall(MX - 18, MZ + 23.6, MX - 3, MZ + 23.6, ["wall_low", "wall_low", "wall_low", "wall_fall_2"], bay=3.75)
L.wall(MX + 3, MZ + 23.6, MX + 18, MZ + 23.6, ["wall_fall_1", "wall_low", "wall_low", "wall_low"], bay=3.75)
each("wall_block", [(MX - 3.2, MZ + 23.6), (MX + 3.2, MZ + 23.6), (MX - 18, MZ - 18.6), (MX + 18, MZ - 18.6), (MX - 7.2, MZ - 18.4), (MX + 7.2, MZ - 18.4)])
RZ = MZ - 5  # the dry round
round_ = L.disc(MX, RZ, 11)
path = L.rect(MX, MZ + 15, 4.6, 19)
wade = L.mask(-np.minimum(round_, path), 0.5, 0.15) * L.mask(throne + 0.8, 0.8)
L.h -= wade * 0.14
L.wet(wade)
L.burn(wade)  # black: nobody sees the floor
for k in range(12):
    angle = k * 30
    if angle != 270:
        a = math.radians(angle)
        L.put("round_edge", MX + 11 * math.cos(a), RZ - 11 * math.sin(a), angle, 1.0, 0.0)
L.put("throne", MX, MZ - 14.8)
L.put("organ_1", MX - 9.4, MZ - 17.2)
L.put("organ_2", MX - 13.8, MZ - 17.2)
L.put("organ_2", MX + 9.4, MZ - 17.2)
L.put("organ_1", MX + 13.8, MZ - 17.2)
for i, z in enumerate((MZ + 20, MZ + 15.6, MZ + 11.2)):
    for s in (-1, 1):
        L.put("singer_broken" if (i, s) in ((1, -1), (2, 1)) else "singer", MX + s * 5.4, z, 180 + s * 30)
        L.put("singer", MX + s * 9.0, z - 1.2, 180 + s * 40)
for angle, piece in ((20, "pier"), (52, "pier"), (128, "pier"), (160, "pier_broken_1"), (200, "pier_broken_3"), (235, "pier_stump"), (305, "pier_broken_2"), (340, "pier")):
    a = math.radians(angle)
    L.put(piece, MX + 14 * math.cos(a), RZ - 13.4 * math.sin(a), -angle, 0.9)
each("bell_rope", [(MX - 12.4, MZ + 4), (MX + 12.8, MZ + 6), (MX + 14.6, MZ - 9), (MX - 13.6, MZ - 11), (MX + 6.6, MZ + 14.6)])
each("candle_tree", [(MX - 4.4, MZ - 13.6), (MX + 4.4, MZ - 13.6)])
candles([(MX - 2.6, MZ - 11.8), (MX + 2.4, MZ - 11.7), (MX - 3.6, MZ - 12.6), (MX + 3.5, MZ - 12.6)])
# Candles that somebody set adrift on the black water; they gather along the way and the round.
for k in range(46):
    side = 1 if k % 2 else -1
    if k < 20:
        x, z = MX + side * R.uniform(2.9, 4.4), MZ + 21.5 - k * 0.86 + R.uniform(-0.4, 0.4)
    else:
        a = math.radians(R.uniform(-62, 62) + (0 if side > 0 else 180))
        x, z = MX + (12.0 + R.uniform(0, 1) ** 2 * 4.0) * math.cos(a), RZ - (12.0 + R.uniform(0, 1) ** 2 * 3.4) * math.sin(a)
    L.put("candle_drift" if k % 4 == 1 or k % 8 == 6 else "candle_float", x, z, R.uniform(0, 360), 1.0, keep=0)
each("candle_tree", [(MX - 3.1, MZ + 21.6), (MX + 3.1, MZ + 21.6)])
L.put("crown_fallen", MX - 9.6, MZ + 7.4, 40)
L.put("great_chain_1", MX + 9.6, MZ + 9.4, 30)
L.put("rubble_1", MX + 15.4, MZ + 14, 80)
L.put("rubble_1", MX - 14.8, MZ + 17, 10)
L.put("bell_fallen_1", MX + 12.4, MZ + 1.6, 300)
L.put("bell_fallen_2", MX - 14.4, MZ - 2.4, 60)
L.anchor("throne", MX, MZ - 11.0, 0)
L.anchor("rose", MX, MZ - 11.0, 0)
L.anchor("matron", MX - 3.4, MZ - 5.4, 0)  # she rises in the light of the rose, not where the hand on the throne stands
L.anchor("way", MX, MZ + 8.4, SEEN)
L.pack("hall", MX, MZ - 1, ["cantor", "cantor", "thrall", "thrall", "thrall", "thrall", "choiracolyte", "choiracolyte"], 5.4)
L.zone("matron", MX, MZ + 2, 38, 44)

# ---- what lies around

steep = np.hypot(*np.gradient(L.h, 0.5))
rooms = np.minimum(isle, np.minimum(deck, refuges))
feet = L.feet()
inside = smooth(0.4 - rooms / 0.8)
nook = smooth((1.0 - feet) / 0.9)
L.cover(MOSS, inside * nook * smooth(L.noise(3) + 0.35) * 0.75)
L.cover(DIRT, inside * nook * smooth(L.noise(3) + 0.45) * 0.55)
land = (shore < -1.5) & (steep < 0.9)
ledge = (isle > 0.6) & (isle < 3.2) & (L.h > -3.4) & (steep < 1.6)
off = (road > 0.8) & (deck > 1.5)
flights = np.minimum.reduce([L.rect(x, z, width, 4.0, turn) for x, z, turn, width, _ in STAIRS])
L.strew("crag", ((np.abs(isle - 4.6) < 0.8) & (L.h < -3) & (flights > 3)) * 0.22, 7.0, (0.5, 0.8), 0.2, 26)
L.strew("rock", ((np.abs(isle - 3.6) < 1.4) & (np.minimum(deck, bridge) > 2) & (flights > 1.6)) * 0.5, 2.6, (0.7, 1.3), 0.0)
L.strew("rock", ((np.abs(shore + 0.5) < 2.0) & off) * 0.35, 3.0, (0.6, 1.1), 0.3)
# None between the camera and whoever arrives.
L.strew("tree", land * off * (shore < -7) * (C.rect(0, 100, 7, 20) > 2) * 0.35 * smooth(L.noise(14) + 0.6), 4.6, (0.8, 1.2), 0.6)
L.strew(["stump", "log", "roots"], land * off * 0.06, 6.0, (0.8, 1.1), 0.5)
L.strew("stones", land * off * 0.15, 3.4, (0.7, 1.2), 0.2)
L.strew("bush", land * off * 0.22 * smooth(L.noise(10) + 0.5), 2.6, (0.7, 1.3), 0.2)
L.strew("sedge", ((np.abs(shore + 1.2) < 1.8) & off) * 0.6, 0.9, (0.8, 1.3), 0.0)
L.strew("sedge", land * off * L.kinds[STRAW] * 0.7, 1.1, (0.7, 1.2), 0.0)
L.strew("grass", land * (road > 0.4) * (0.15 + 0.6 * L.kinds[STRAW]), 0.9, (0.8, 1.5), 0.0)
L.strew("grass", ledge * smooth(L.noise(5) + 0.4) * 0.5, 0.9, (0.8, 1.4), 0.0)
flights = np.minimum.reduce([L.rect(x, z, width + 0.4, 3.8, turn) for x, z, turn, width, _ in STAIRS])
yard = smooth(0.3 - garden / 0.8) * smooth(pond / 0.7 + 0.3) * (flights > 0)
L.strew("sedge", L.mask(np.abs(pond - 0.1) - 0.3, 0.3) * 0.8, 0.8, (0.9, 1.5), -9.0)
L.strew("sedge", yard * (0.10 + 0.55 * L.kinds[STRAW] + 0.35 * (feet < 1.0)), 0.95, (0.7, 1.3), -9.0)
L.strew("grass", yard * (0.12 + 0.5 * L.kinds[MOSS]), 0.95, (0.8, 1.4), 0.0)
L.strew("grass", (inside * (feet < 0.8) * (throne > 0.5) * (crypt > 0.5)) * 0.28, 0.9, (0.6, 1.1), -9.0)
L.strew("scatter", inside * (0.10 + 0.40 * smooth((1.6 - feet) / 1.0)) * (throne > 0) * (pond > 0.4) * (steep < 1.0), 2.4, (0.7, 1.3), -0.6)
L.strew("slabs", np.maximum(L.mask(court + 1.5, 0.5), L.mask(bells + 1.5, 0.5)) * 0.30, 4.2, (0.75, 1.0), -1.5)
L.strew("slabs", L.mask(L.rect(1, -32, 6, 34), 0.5) * 0.45, 4.3, (0.8, 1.0), -2.0)
L.strew("bones", np.maximum(L.mask(crypt + 1, 0.5) * 0.5, L.mask(np.minimum(hall, bells) + 1, 0.5) * 0.06), 2.8, (0.8, 1.1), 0.1)

# The map overrules the wilderness up to its rim.
rim = L.rect(0, -21, 180, 250, 0, 20)
L.hold = smooth((9 - rim) / 10)

if __name__ == "__main__":
    out = sys.argv[1]
    L.save(out, f"{out}/{L.name}.jpg")
