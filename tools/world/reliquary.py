#!/usr/bin/env python3
"""Chapter I, the Ashen Reliquary: a burned pilgrims' abbey above a gorge.

    python3 tools/world/reliquary.py <out dir>      writes reliquary.map and reliquary.jpg

South to north: the camp in the old gatehouse, the pilgrims' road along the gorge,
the crossing with the saint; west of it the ossuary field, east the vault chapel;
up the stairs the cloister (the sanctum), behind the round door the nave with the
altar of ash. The camera looks north-east: high walls stand north and east of a
place, broken ones south and west.
"""

import math
import sys

import numpy as np

from land import ASH, COBBLES, CRAZED, DIRT, FLAGS, MOSS, MUD, RUBBLE, STRAW, Land, smooth

L = Land("reliquary", -72, -118, 72, 82, seed=11)
R = L.rng

# ---- the lie of the land

L.h += L.noise(38) * 1.3 + L.noise(10) * 0.28 + L.noise(3) * 0.05
rim = L.rect(0, -18, 128, 182, 0, 20)
L.raise_(smooth((rim + 9) / 13), 4.2)
L.h += smooth((rim + 12) / 10) * L.noise(7) * 1.1

L.cover(DIRT, L.mask(-L.noise(16) * 5 - 0.6, 4))
L.cover(STRAW, L.mask(-L.noise(12) * 5 + 1.2, 3) * 0.9)
L.cover(MOSS, L.mask(-L.noise(18) * 5 + 2.6, 3) * 0.7)
L.cover(RUBBLE, L.mask(-L.noise(7) * 4 + 2.4, 2))

# The gorge west of the road.
gorge = L.poly([(-74, 60), (-40, 54), (-19, 52), (-14.5, 44), (-16.5, 34), (-15.5, 26), (-20, 19), (-34, 23), (-56, 26), (-74, 24)])
L.raise_(L.mask(gorge + 0.6, 3.4, 1.5, 6), -17)
L.h += L.mask(gorge + 4, 4) * L.noise(6) * 2.2
L.cover(RUBBLE, L.mask(gorge - 1.0, 2.5, 1.0) * 0.8)
L.drop = -5.0

# ---- floors

camp = L.rect(0, 62, 27, 23, 0, 3)
L.level(L.mask(camp - 1.5, 4), 0.35)
L.cover(DIRT, L.mask(camp - 0.5, 2.5, 1.2) * 0.85)
L.cover(STRAW, L.mask(L.disc(-6.5, 59.5, 6.5), 3, 2) * smooth(L.noise(3) + 0.4) * 0.8)
# Many feet have trodden the same ways: from the road to the fire, to the beds, to the
# trader and to the well. Wheels have cut in where the cart was pushed aside.
for way, wide in (
    ([(0.2, 66.5), (-2.9, 65.4), (-3.7, 63.4), (-4.0, 61.5)], 1.9),
    ([(-4.0, 61.5), (-6.8, 59.4), (-9.0, 57.6)], 1.2),
    ([(-4.0, 61.5), (-4.9, 58.8), (-5.0, 56.6)], 1.2),
    ([(-4.0, 61.5), (-6.6, 63.6), (-7.6, 65.4)], 1.1),
    ([(-0.4, 60.6), (3.6, 59.6), (6.4, 58.2)], 1.6),
    ([(0.6, 63.6), (4.2, 65.4), (6.6, 66.6)], 1.4),
):
    L.cover(MUD, L.mask(L.line(way) - wide / 2, 0.9, 0.4) * 0.92)
for off in (-0.62, 0.62):
    track = L.line([(0.9 + off, 49.5), (2.2 + off, 51.8), (5.6, 53.6 + off), (9.0, 54.6 + off)])
    L.h -= smooth(1 - track / 0.30) * 0.05
    L.cover(MUD, L.mask(track - 0.14, 0.25, 0.1))
    L.wet(L.mask(track - 0.12, 0.3, 0.1), 0.8)
hearth = L.disc(-4.0, 61.5, 2.3)
L.cover(MUD, L.mask(hearth, 1.2, 0.6))
L.cover(ASH, L.mask(hearth + 1.2, 0.5, 0.3) * 0.85)
L.burn(L.mask(hearth + 0.9, 1.0, 0.4), 0.9)
L.cover(FLAGS, L.mask(L.disc(7.6, 67.0, 2.9), 0.7, 0.5) * 0.95)

plaza = L.disc(0, 1, 11.5)
L.level(L.mask(plaza - 2, 5), 0.0)
L.cover(DIRT, L.mask(plaza - 2.2, 2.5, 1.2))
L.cover(FLAGS, L.mask(plaza - 0.4, 0.9, 0.8) * (1 - 0.55 * smooth(L.noise(4) * 1.4 - 0.3)))
L.cover(CRAZED, L.mask(L.disc(0, 1, 4.4), 0.4))

yard = L.rect(-45, -1, 44, 44, 0, 8)
L.level(L.mask(yard, 7) * 0.8, -1.1)
L.h += L.mask(yard, 5) * L.noise(5) * 0.16
L.cover(MUD, L.mask(yard - 1, 3, 1.5) * smooth(L.noise(9) * 1.2 + 0.5) * 0.9)
L.cover(STRAW, L.mask(yard, 3) * smooth(L.noise(6) * 1.4 + 0.1) * 0.85)
L.cover(MOSS, L.mask(yard, 3) * smooth(L.noise(8) * 1.5 - 0.35) * 0.9)
L.wet(L.mask(yard, 5) * smooth(-L.noise(8) * 1.5 + 0.15), 0.9)

chapel = L.rect(37, 1, 30, 18)
L.level(L.mask(chapel - 1.2, 4), 0.6)
L.cover(CRAZED, L.mask(chapel, 0.8, 0.3))
L.cover(FLAGS, L.mask(L.rect(37, 1, 28, 4.6), 0.3) * 0.95)
L.wet(L.mask(chapel, 1) * smooth(-L.noise(5) * 1.3), 0.7)

UP = 1.7
cloister = L.rect(0, -36, 44, 40)
nave = L.rect(0, -84, 31, 58)
L.level(L.mask(cloister - 1.0, 2.2), UP)
L.level(L.mask(nave - 1.0, 2.2), UP)
L.cover(FLAGS, L.mask(cloister, 0.6))
garth = L.rect(0, -36, 28, 24)
L.level(L.mask(garth, 0.8), UP - 0.12)
L.cover(ASH, L.mask(garth, 0.5, 0.2))
L.cover(DIRT, L.mask(garth + 1.5, 2, 1.0) * smooth(L.noise(5) + 0.4))
L.cover(STRAW, L.mask(garth + 0.5, 1.5) * smooth(L.noise(4) * 1.6 - 0.2) * 0.9)
L.cover(CRAZED, L.mask(L.rect(0, -36, 28, 3.0), 0.6, 0.35) * 0.9)
L.cover(CRAZED, L.mask(L.rect(0, -36, 3.0, 24), 0.6, 0.35) * 0.9)
L.cover(CRAZED, L.mask(L.disc(0, -36, 4.2), 0.6, 0.3))

L.cover(CRAZED, L.mask(nave, 0.6))
L.cover(FLAGS, L.mask(L.rect(0, -84, 11.4, 58), 0.4))
L.cover(CRAZED, L.mask(L.rect(0, -84, 3.2, 58), 0.25))
L.wet(L.mask(nave, 1) * smooth(-L.noise(6) * 1.3 + 0.30), 0.95)
L.wet(L.mask(cloister, 1) * smooth(-L.noise(7) * 1.3 - 0.1), 0.8)
L.burn(L.mask(L.disc(0, -98, 9), 9, 2.0), 0.85)
L.burn(L.mask(nave, 2) * smooth(L.noise(7) * 1.5 - 0.3), 0.75)
L.burn(L.mask(garth, 3) * smooth(L.noise(5) * 1.4 - 0.2), 0.7)
L.burn(L.mask(chapel, 3) * smooth(L.noise(6) * 1.4 - 0.4), 0.6)

# ---- ways

road = L.road([(0, 74), (0, 62), (0, 49), (-3.5, 42), (-7.5, 34), (-7, 26), (-2.5, 18), (0, 11)], 4.6)
west = L.road([(-9, 1), (-18, 2.5), (-25, 1), (-36, -2), (-48, -5)], 3.4, DIRT, MUD, 0.12)
east = L.road([(10, 1), (16, 2), (23, 1)], 3.8)
south = L.road([(0, 73), (3, 82)], 4.0, DIRT)
# The old roads to the patrols that did not come back.
westward = L.road([(-40, -3.5), (-43.5, -9), (-47.5, -15), (-57, -20), (-72, -18)], 3.4, DIRT, MUD, 0.12)
eastward = L.road([(31, 8.5), (32.4, 13), (37, 20), (47, 28.5), (58, 31.8), (72, 34)], 3.4, DIRT)
L.wet(L.mask(road - 1.8, 1.5) * smooth(-L.noise(5) * 1.5 + 0.05), 0.9)
L.wet(L.mask(west - 1.5, 2) * smooth(-L.noise(5) * 1.4 + 0.2), 1.0)

# The stairs, and the landing between their top and the floor of the cloister.
stairs = L.rect(0, -13.4, 8.2, 5.6)
L.level(L.mask(L.rect(0, -15.2, 8.2, 2.8), 0.4), UP)
L.cover(FLAGS, L.mask(stairs, 0.4))
L.ramp(0, -12.4, 8.2, 3.4, 0.0, UP)

# ---- the camp

L.wall(-13, 51, -5, 51, ["wall_ruined", "wall"])
L.wall(5, 51, 13, 51, ["wall_window_ruined", "wall_ruined"])
for x in (-3.6, 3.6):
    L.put("wall_block", x, 51, 0, 1.12)
L.put("arch_stub_1", -3.0, 51, 0, 0.92)
L.put("banner_1", -3.6, 51.68, 0, 1.05)
L.put("banner_2", 3.6, 51.68, 0, 1.05)
L.wall(13, 51, 13, 71, ["wall_ruined", "wall_window_ruined", "wall", "wall_fall_1", "wall_low"])
L.put("wall_block", 13, 51)
L.put("buttress", 14, 59, 90)
L.wall(-13, 71, -13, 51, ["wall_low", None, "wall_low", "wall_low", "wall_fall_2"])
L.put("wall_block_low", -13, 71)
L.wall(-13, 73, -5, 73, ["wall_low", "wall_low"])
L.wall(5, 73, 13, 73, ["wall_low", "wall_low"])
for x in (-4.2, 4.2):
    L.put("wall_block_low", x, 73)
# Around the fire they sleep, east of the road they trade.
FX, FZ = -4.0, 61.5
L.put("campfire", FX, FZ)
L.put("pot", FX, FZ, 20)
L.put("log_1", FX - 1.7, FZ + 2.0, 322, 0.62)
L.put("log_2", FX + 1.7, FZ - 1.9, 316, 0.52)
L.put("bench", FX - 2.5, FZ - 0.9, 68)
L.put("sacks_2", -2.5, 57.4, 20, 0.9)
# The tents stand beyond the fire and open towards it: nobody looks at their backs.
for x, z, t, roll in ((-5.0, 55.2, 6, 1), (-9.6, 57.2, 40, 2)):
    L.put("tent", x, z, t)
    L.put(f"bedroll_{roll}", x, z, t)
L.put("bedroll_2", -8.2, 64.6, 62)
L.put("bedroll_1", -6.4, 66.3, 28)
L.put("woodpile", -11.3, 63.4, 48)
L.put("lanterns", -7.4, 54.0, 8)
L.put("lanterns", 7.4, 62.0, 336)
L.put("stores_3", -2.7, 55.4, 30)
L.put("sacks_1", -7.6, 55.2, 20)
L.put("rack", -8.6, 68.2, 332)
L.put("stores_1", -11.0, 60.8, 40)
L.put("goods", -11.0, 54.0, 78)
# the merchant's corner
L.put("awning", 10.4, 58.4, 284, 1.12)
L.put("goods", 11.4, 59.4, 14, 0.9)
L.put("stores_2", 11.3, 57.3, 95, 0.9)
L.put("sacks_2", 10.2, 57.0, 60, 0.9)
L.put("cart", 9.2, 54.6, 196)
L.put("table", 6.2, 59.4, 320)
L.put("stores_1", 11.4, 62.2, 95)
L.put("sacks_1", 9.9, 62.4, 200)
L.put("lamp_post", 4.7, 56.0, 60)
L.put("candle_floor_2", 4.9, 58.0, 10, 0.9)
L.put("brazier", 10.6, 53.4)
L.put("well", 7.6, 67.0)
L.put("rubble_2", -11.6, 69.4, 30)
L.put("rubble_3", 11.4, 70.4, 80)
L.put("lamp_post", -4.6, 52.6, 200)
L.put("lamp_post", -8.7, 60.6, 300)
L.put("brazier", 4.9, 52.9)
L.put("lamp_post", 2.9, 70.6, 30)
# A mourner of stone keeps watch over the well.
L.put("mourner", 9.4, 65.0, 316, 1.15)
L.put("candle_floor_2", 8.7, 65.9, 40, 0.8)
L.put("candle_floor_1", 10.2, 66.0, 10, 0.7)
L.put("signpost", 3.6, 48.6, 20)
for x, z, t in ((-13.0, 65.0, 90), (-3.4, 75.2, 12), (5.6, 75.0, -14)):
    L.put("stakes", x, z, t)
L.anchor("spawn", -3.2, 65.3, 192)
L.anchor("merchant", 7.4, 58.0, 320)
L.anchor("well", 7.6, 67.0)
L.anchor("watch", 2.4, 52.6, 320)
L.anchor("camp", 0, 62)
L.anchor("out_south", 3, 80, 0)
L.zone("camp", 0, 62, 30, 26)

# ---- the road above the gorge

L.wall(-11.6, 49, -12.6, 41, ["parapet", "parapet"])
L.put("wall_block_low", -11.4, 49.6)
L.put("parapet", -14.0, 35.6, 84)
L.put("parapet", -13.6, 27.6, 98)
L.put("blocks_1", -13.0, 38.4, 20)
L.put("blocks_2", -13.2, 29.6, 70)
L.put("scatter", -10.6, 38.0)
# One of the great saints of the bridge has lost its head: it lies beside the road.
L.put("fallen_head", -12.4, 33.2, 322, 1.7)
for x, z, t in ((-15.4, 46.5, 100), (-17.8, 38, 80), (-17.2, 30, 95), (-19, 21.5, 60), (-24, 51.5, 170), (-34, 22, 20)):
    L.put("crag", x, z, t, 0.8, -5.6, keep=0)
L.put("lamp_post", -1.6, 45.6, 150)
L.put("lamp_post", -3.0, 27.4, 200)
# The almonry: the abbey's outer house, its windows on the road, something still burning inside.
HX = 5.4
L.wall(HX, 47, HX, 19, ["wall_window", "wall_ruined", "wall_window", "wall_door", "wall_window", "wall_window_ruined", "wall_ruined"])
for z in (47, 43, 35, 29, 23, 19):
    L.put("buttress", HX - 0.45, z, 270)
L.put("wall_block", HX, 47, 0, 1.05)
L.put("wall_block", HX, 19, 0, 1.05)
L.wall(HX, 47, 13, 51, ["wall_fall_2", "wall_low"])
L.wall(12.4, 14.6, HX, 19, ["wall_low", "wall_fall_1"])
for z in (45, 37, 28.6):
    L.put("brazier", HX + 1.9, z, 0, 1.2)
L.put("rubble_1", HX + 1.2, 33.2, 80)
L.put("banner_1", HX - 0.52, 41.0, 270)
L.put("banner_2", HX - 0.52, 25.0, 270)
L.put("firebowl", HX - 2.0, 30.9, 0, 0.72)
L.put("shrine", 1.9, 37.4, 320)
L.put("candle_floor_2", 1.2, 38.7)
L.put("candle_floor_1", 2.9, 38.5, 40, 0.8)
L.put("rubble_2", 3.6, 20.6, 130)
L.put("rubble_3", 3.9, 26.0, 88)
L.put("grave", 1.8, 27.4, 262)
L.put("grave", 2.2, 24.2, 275, 1.1)
L.put("grave", 2.4, 22.6, 268, 0.95)
L.put("cart", -2.0, 31.6, 330)
L.put("stores_1", 1.2, 30.0, 80)
L.put("bones_1", -4.6, 37.8)
L.put("bones_2", -7.8, 28.6)
L.cover(FLAGS, L.mask(L.rect(HX - 2.4, 33, 4.4, 26), 0.8, 0.7) * 0.85)
L.anchor("shrine_road", 1.9, 37.4, 320)
L.anchor("ravens_road", -9.0, 32.0)
# The first two are small, and the second stands well behind the first.
L.pack("road_a", -5.6, 36.0, ["skeleton", "skeleton", "skeleton"], 2.4)
L.pack("road_b", -4.6, 19.0, ["skeleton", "skeleton", "bonestalker", "acolyte"], 2.8)

# ---- the crossing

L.put("dais", 0, 1, 0, 0.9, 0.0, keep=3)
L.put("plinth", 0, 1, 0, 1.15, 0.32)
L.put("saint", 0, 1, 322, 1.2, 0.32 + 1.10 * 1.15, keep=0)
for k in range(4):
    a = math.radians(45 + 90 * k)
    L.put("brazier", 6.6 * math.cos(a), 1 - 6.6 * math.sin(a), 45 + 90 * k, 1.1)
L.wall(-12, -9.4, -4, -9.4, ["wall_window_ruined", "wall_ruined"])
L.wall(4, -9.4, 12, -9.4, ["wall_ruined", "wall_window_ruined"])
for x in (-4.6, 4.6):
    L.put("wall_block", x, -9.6, 0, 1.0)
    L.put("firebowl", x * 1.12, -6.6, 0, 0.8)
# A screen of three arches before the stairs.
for x in (-1.5, 1.5):
    L.put("pier", x, -9.5, 0, 0.5)
for x in (-3.0, 0.0, 3.0):
    L.put("arch", x, -9.5, 0, 0.5, 0.0, keep=0)
L.put("wall_block", -12.4, -9.4)
L.put("wall_block", 12.4, -9.4)
# East: the gate to the chapel between tall windows.
L.wall(12.4, -1.6, 12.4, -9.4, ["wall_window", "wall_ruined"])
L.wall(12.4, 14.6, 12.4, 4.6, ["wall_fall_1", "wall_window_ruined", "wall_window"], bay=3.33)
for z in (-1.4, 4.4):
    L.put("pier", 12.4, z, 0, 0.72)
L.put("arch", 12.4, 1.5, 90, 0.967, -1.33, keep=0)
L.put("wall_block", 12.4, 14.6, 0, 0.95)
L.wall(-12.4, -5.4, -12.4, -9.4, ["wall_fall_2"])
L.put("pier_broken_3", -12.2, -2.8)
L.put("pier_stump", -12.2, 5.2)
L.wall(-12.4, 14.0, -12.4, 6.0, ["wall_low", "wall_low"])
L.put("pier_drum_1", 9.6, 9.4, 35)
L.put("pier_drum_2", -9.2, 9.6, 120)
L.put("rubble_1", 10.2, -7.6, 60)
L.put("rubble_2", -10.4, -7.4, 10)
L.put("rubble_4", 10.8, 11.6, 0)
L.put("banner_1", -4.6, -8.98, 0)
L.put("banner_2", 4.6, -8.98, 0)
L.put("tomb_1", -8.6, 12.6, 20)
L.anchor("crossing", 0, 1)
L.put("lectern", 0, 5.8, 320)
L.anchor("lore_0", 0, 5.8, 320)
L.pack("crossing", 2.0, -3.0, ["skeleton", "skeleton", "skeleton", "acolyte", "acolyte", "marksman", "marksman"], 4.4)

# ---- the ways to the west and the east

L.wall(-14.6, -2.6, -22.6, -1.2, ["wall_low", "parapet"])
L.wall(-22.0, 4.4, -14.4, 5.4, ["parapet", "wall_low"])
L.put("lamp_post", -18.4, -0.6, 90)
L.put("tree_3", -17.6, -6.4, 40, 1.1)
L.put("blocks_1", -15.6, 7.2, 30)
for x, z, t in ((-20.6, -5.0, 8), (-15.4, -5.6, -6), (-19.8, 7.6, 172)):
    L.put("grave", x, z, t, 1.1)
L.put("candle_floor_2", -20.0, -4.4, 0, 0.8)
L.wall(14.6, -1.8, 21.4, -1.8, ["parapet", "wall_low"], bay=3.4)
L.wall(21.4, 5.4, 14.6, 5.4, ["wall_low", "parapet"], bay=3.4)
L.put("lamp_post", 17.8, 3.9, 270)
L.put("tree_1", 18.2, -6.2, 200, 1.0)
for x, z, t in ((15.4, -4.6, 4), (20.2, -4.2, -8), (16.4, 8.0, 185)):
    L.put("grave", x, z, t, 1.1)
L.put("tomb_2", 19.0, 9.0, 12)

# ---- stairs to the sanctum

L.put("steps", 0, -12.4, 0, 1.0, 0.0, keep=0)
L.props[-1] = (L.props[-1][0], 2.0, -12.4, 0.0, 1.0, 0.0)
L.put("steps", -2.0, -12.4, 0, 1.0, 0.0, keep=0)
for x in (-4.35, 4.35):
    L.put("step_cheek", x, -12.4, 0)

# ---- the ossuary field

for ax, az, bx, bz in ((-66, -22, -24, -22),):
    L.wall(ax, az, -54, az, ["fence_1"], bay=3.0)
    L.wall(-50, az, bx, bz, ["fence_1", "fence_2"], bay=3.0)
L.wall(-24, -22, -24, -4, ["fence_2", "fence_1"], bay=3.0)
L.wall(-24, 6, -24, 20, ["fence_1", "fence_2"], bay=3.0)
L.wall(-24, 20, -62, 20, ["wall_low", "wall_low", None, "wall_low"])
for x, z in ((-24, -22), (-24, -4), (-24, 6), (-54, -22), (-50, -22), (-66, -22)):
    L.put("fence_post", x, z, 0, 1.15)
for x, z in ((-23.6, -4.2), (-23.6, 6.2)):
    L.put("lamp_post", x + 1.4, z, 0)
for i in range(7):
    for j in range(8):
        x, z = -62 + i * 5.4 + R.normal(0, 0.35), -18 + j * 4.7 + R.normal(0, 0.4)
        if abs(z - np.interp(x, [-48, -36, -25], [-5, -2, 1])) < 3.4 or math.hypot(x + 50, z + 6) < 9.5 or math.hypot(x + 30, z - 4.6) < 2.4 or (-46 < x < -24 and -17 < z < -9.4) or z > 17 or R.random() < 0.12:
            continue
        tilt = R.normal(0, 7)
        L.put("grave", x, z, 90 + tilt, R.uniform(0.95, 1.2))
        if R.random() < 0.18:
            L.put("candle_floor", x + 0.7, z + R.uniform(-0.3, 0.3), R.uniform(0, 360), 0.7, keep=0)
for x, z, t in ((-31, 9, 12), (-39, 12.5, -8)):
    L.put("tomb", x, z, t)
# What stands of the charnel house: a row of arches over the tombs.
for i, x in enumerate((-44, -38, -32, -26)):
    L.put(["pier_broken_1", "pier", "pier", "pier_broken_2"][i], x, -12.6)
L.put("arch", -35, -12.6, 0, 1.0, 0.0, keep=0)
L.put("arch_stub_1", -38, -12.6, 180, 1.0, 0.0, keep=0)
L.put("arch_stub_2", -32, -12.6, 0, 1.0, 0.0, keep=0)
L.wall(-44, -15.4, -26, -15.4, ["wall_ruined", "wall_window_ruined", "wall_low", "wall_ruined"], bay=4.5)
L.put("tomb_1", -35, -11.6, 0)
L.put("tomb_2", -40.8, -12.4, 6)
L.put("bone_heap", -29.4, -13.4, 200, 0.9)
L.put("candle_floor", -34.0, -10.4, 30)
L.put("brazier", -36.9, -10.4, 0, 1.0)
L.cover(CRAZED, L.mask(L.rect(-35, -13, 19, 5.4), 0.7, 0.6) * 0.9)
# The mausoleum with the cache.
mx, mz = -52, -6
L.level(L.mask(L.rect(mx, mz, 12, 12), 1.6), -0.8)
L.cover(CRAZED, L.mask(L.rect(mx, mz, 11, 11), 0.5, 0.2))
L.wall(mx - 5.6, mz - 5.6, mx + 5.6, mz - 5.6, ["wall_ruined", "wall_window", "wall"], bay=3.73)
L.wall(mx - 5.6, mz + 5.6, mx - 5.6, mz - 5.6, ["wall_low", "wall_fall_2", "wall_fall_1"], bay=3.73)
L.put("wall_block", mx - 5.6, mz - 5.6)
L.put("wall_block", mx + 5.6, mz - 5.6)
L.put("pier_broken_1", mx + 5.4, mz - 1.8, 0, 0.8)
L.put("pier_broken_3", mx + 5.4, mz + 2.4, 0, 0.8)
L.put("pier_stump", mx + 5.4, mz + 5.6, 0, 0.8)
L.put("pier_stump", mx - 5.4, mz + 5.6, 0, 0.8)
L.put("bone_heap", mx - 3.2, mz - 3.6, 20)
L.put("bone_heap", mx + 3.4, mz - 3.8, 200, 0.9)
L.put("brazier", mx - 2.6, mz + 1.2)
L.put("brazier", mx + 2.6, mz + 1.2)
L.put("plinth", mx, mz - 1.4)
L.anchor("cache", mx, mz - 1.4, 0)
# The boundary stone of the field; mourners sit by its entry.
L.put("obelisk", -36.6, 6.4, 318, 1.3)
L.put("candle_floor_1", -35.6, 7.6, 0, 0.9)
L.put("mourner", -26.4, -5.6, 330, 1.2)
L.put("mourner", -26.2, 8.0, 312, 1.2)
L.put("lectern", -30, 4.6, 320)
L.anchor("lore_1", -30, 4.6, 320)
L.pack("field_a", -32, -3, ["skeleton", "skeleton", "bonestalker", "bonestalker", "acolyte"], 3.4)
L.pack("field_b", -44, 6, ["bonestalker", "bonestalker", "bonestalker", "marksman", "marksman"], 3.4)
L.pack("cache", mx + 1, mz + 2, ["brute", "skeleton", "skeleton", "skeleton", "acolyte"], 3.4)
L.zone("ossuary", -45, -1, 46, 46)
L.put("rift_shards", -60, 13, keep=6.5)
L.anchor("rift", -60, 13)
L.anchor("ravens_graves", -39.0, 3.0)
L.anchor("out_west", -70, -17, 270)
L.put("lamp_post", -44.6, -12.8, 90)
L.put("lamp_post", -58.6, -17.4, 0)

# ---- the vault chapel

L.wall(22, -8, 50, -8, ["wall_window", "wall", "wall_window_ruined", "wall_ruined", "wall_window", "wall", "wall_window"])
L.wall(22, 10, 50, 10, ["wall_low", "wall_fall_1", None, "wall_low", "wall_low", "wall_low", "wall_ruined"])
L.wall(52, -6, 52, 8, ["wall_window", "wall_window", "wall_window"], bay=4.67)
L.wall(22, 10, 22, 4, ["wall_low"], bay=6)
L.wall(22, -2, 22, -8, ["wall_ruined"], bay=6)
for x in (24.0, 32.0, 40.0, 48.0):
    L.put("buttress", x, -8.5, 180)
for z in (-1.0, 3.4):
    L.put("buttress", 52.5, z, 90)
for x, z in ((22, -8), (51.2, -8), (51.2, 10), (22, 4), (22, -2)):
    L.put("wall_block", x, z, 0, 0.95)
for i, x in enumerate((28, 34, 40, 46)):
    L.put(["pier", "pier_broken_1", "pier_stump", "pier_broken_2"][i], x, -3.4, 0, 0.72)
    L.put(["pier_stump", "pier_broken_3", "pier_stump", "pier_broken_1"][i], x, 5.4, 0, 0.72)
L.put("dais", 47.6, 1, 0, 0.62, 0.0, keep=2.5)
L.put("candle_floor", 45.6, -0.8)
L.put("candle_floor", 45.8, 3.0, 50)
L.put("candle_floor", 49.6, 1.0, 20, 1.2)
L.put("plinth", 47.6, 1, 0, 1.0, 0.16)
L.put("rubble_1", 37.2, 7.6, 15)
L.put("rubble_3", 30.6, -6.2, 5)
L.put("rubble_2", 25.2, 8.0, 80)
L.put("pier_drum_1", 35.6, 1.8, 70, 0.72)
L.put("banner_1", 26, -7.45)
L.put("banner_2", 42, -7.45)
L.anchor("fortune", 47.6, 1, 270)
L.put("chest", 41, -5.6, 340)
L.put("candle_floor_2", 39.7, -6.3, 20, 0.9)
L.put("candle_floor_1", 42.6, -6.6, 140, 1.0)
L.anchor("vault", 41, -5.6, 340)
L.put("lectern", 33, -5.9, 330)
L.anchor("lore_2", 33, -5.9, 330)
L.pack("chapel_a", 30, 1, ["skeleton", "skeleton", "skeleton", "skeleton", "acolyte", "acolyte"], 3.4)
L.pack("chapel_b", 42, 2, ["marksman", "marksman", "bonestalker", "bonestalker", "bonestalker", "acolyte"], 3.4)
L.zone("chapel", 37, 1, 32, 20)
L.anchor("out_east", 70, 34, 90)
L.put("lamp_post", 35.4, 13.4, 270)
L.put("lamp_post", 49.0, 26.6, 0)
L.anchor("ravens_east", 41.5, 17.5)

# ---- the cloister

W, N, S = 21.0, -55.0, -17.0
L.wall(-W, S, -5, S, ["wall_low", "wall_low", "wall_low", "wall_fall_2"])
L.wall(5, S, W, S, ["wall_low", "wall_low", "wall_low", "wall_low"])
L.put("wall_block", -4.6, S)
L.put("wall_block", 4.6, S)
L.wall(-W, -53, -W, S, ["wall_low"] * 4 + [None] + ["wall_low"] * 4)
L.wall(W, S, W, -53, ["wall", "wall_window", "wall", "wall_window_ruined", "wall_ruined", "wall_window", "wall", "wall_window", "wall"])
for z in (-21, -29, -37, -45):
    L.put("buttress", W + 0.5, z, 90)
L.put("wall_block", W, S)
L.put("wall_block_low", -W, S)
gx, gz = 13.4, 11.6
for i in range(8):
    x = -gx + i * 2 * gx / 7
    L.put(["pier", "pier_broken_1", "pier", "pier"][i % 4], x, -36 - gz, 0, 0.60)
    if i not in (3, 4):
        L.put(["pier_stump", "pier_broken_3", "pier_stump"][i % 3], x, -36 + gz, 0, 0.60)
for i in range(1, 6):
    z = -36 - gz + i * 2 * gz / 6
    L.put(["pier", "pier", "pier_broken_1"][i % 3], gx, z, 0, 0.60)
    if i != 3:
        L.put(["pier_broken_3", "pier_stump"][i % 2], -gx, z, 0, 0.60)
for i in range(3):
    x = -gx + (i * 2 + 2.5) * 2 * gx / 7
    if i != 1:
        L.put("arch", x, -36 - gz, 0, 0.638, 0.0, keep=0)
for i in (2, 5):
    L.put("arch", gx, -36 - gz + (i - 0.5) * 2 * gz / 6, 90, 0.644, 0.0, keep=0)
L.put("tree_2", -7.2, -41.5, 30, 1.0)
L.put("tree_4", 8.6, -30.2, 200, 0.9)
L.put("roots_1", 8.0, -42.5, 60)
L.put("tomb_2", -9.8, -29.8, 15)
L.put("rubble_1", 17.4, -26.0, 90)
L.put("rubble_2", -17.6, -46.0, 20)
L.put("rubble_3", 17.8, -46.4, 85)
for x, z in ((-16.8, -21), (17.4, -21), (-17.0, -51), (17.4, -51)):
    L.put("brazier", x, z, 0, 1.1)
L.put("lamp_post", -11.4, -26.6, 200)
L.put("plinth", 0, -36)
# Four saints look into the garth from its corners.
for x in (-10.4, 10.4):
    for z in (-44.8, -27.2):
        L.put("plinth", x, z, 0, 0.95)
        L.put("saint", x, z, math.degrees(math.atan2(-x, -36 - z)), 1.05, 1.10 * 0.95, keep=0)
L.put("shrine", 17.6, -36, 320)
# A second well before the round door: whoever falls behind it does not walk the whole way.
L.put("well", -11.4, -51.5)
L.put("candle_floor", -13.2, -52.9, 20)
L.put("candle_floor", -9.7, -53.0, 80, 0.9)
L.anchor("weapon_shrine", 0, -36, 0)
L.anchor("sanctum", 0, -36, 0)
L.anchor("storm", 17.6, -36, 320)
L.anchor("well_cloister", -11.4, -51.5)
L.anchor("ravens_garth", -7.5, -41.0)
L.pack("sanctum", 0, -39, ["vhal", "skeleton", "skeleton", "acolyte"], 4.0)
L.zone("cloister", 0, -36, 44, 40)

# ---- the round door

L.wall(-W, N, -7, N, ["wall_window", "wall", "wall_window", "wall"], bay=3.5)
L.wall(7, N, W, N, ["wall", "wall_window", "wall", "wall_window"], bay=3.5)
for x in (-5.6, 5.6):
    L.put("wall_block", x, N, 0, 1.35)
    L.put("pinnacle", x, N, 0, 1.2, 6.2, keep=0)
    L.put("plinth", x * 1.06, N + 3.2, 0, 1.25)
    L.put("saint", x * 1.06, N + 3.2, -14 if x > 0 else 14, 1.75, 1.10 * 1.25, keep=0)
    L.put("firebowl", x * 1.75, N + 3.4, 0, 0.9)
L.put("wall_block", -W, N)
L.put("wall_block", W, N)
L.put("gate_ring", 0, N)
L.anchor("gate", 0, N, 0)

# ---- the nave

AX, WX = 7.0, 14.6
bays = [-61 - i * 6 for i in range(7)]
for i, z in enumerate(bays):
    L.put(["pier", "pier", "pier_broken_1", "pier", "pier_broken_2", "pier", "pier"][i], AX, z)
    L.put(["pier_broken_2", "pier_stump", "pier_broken_3", "pier_stump", "pier_broken_1", "pier_stump", "pier_broken_2"][i], -AX, z)
for i in (0, 5):
    L.put("arch", AX, bays[i] - 3, 90, 1.0, 0.0, keep=0)
L.put("arch_stub_1", AX, bays[3], 90, 1.0, 0.0, keep=0)
L.put("arch_stub_2", AX, bays[1], 90, 1.0, 0.0, keep=0)
L.wall(WX, -57, WX, -109, ["wall_window", "wall", "wall_window", "wall_window_ruined", "wall_ruined", "wall_window", "wall", "wall_window", "wall_window", "wall", "wall_window", "wall", "wall_window"])
for z in (-61, -69, -77, -85, -93, -101):
    L.put("buttress", WX + 0.5, z, 90)
L.wall(-WX, -109, -WX, -57, ["wall_ruined", "wall_low", "wall_low", None, "wall_low", "wall_fall_1", "wall_low", "wall_low", None, "wall_low", "wall_low", "wall_low", "wall_ruined"])
L.wall(-WX, -111, -2.1, -111, ["wall_window", "wall_window", "wall_window"], bay=4.17)
L.wall(2.1, -111, WX, -111, ["wall_window", "wall_window", "wall_window"], bay=4.17)
L.put("wall_window_1", 0, -111, 0, 1.12)
for x in (-WX, -8.2, -2.3, 2.3, 8.2, WX):
    L.put("wall_block", x, -111.2, 0, 1.1)
    L.put("buttress", x, -111.8, 180, 1.05)
L.level(L.mask(L.rect(0, -101.5, 13.2, 14), 0.5), UP + 0.36)
L.put("dais", 0, -99, 0, 1.0, -0.36, keep=0)
L.put("altar", 0, -103.6, 0, 1.15)
L.put("firebowl", -5.0, -104.6, 0, 1.0)
L.put("firebowl", 5.0, -104.6, 0, 1.0)
# The two founders behind the altar, lit from below.
for x in (-7.8, 7.8):
    L.put("plinth", x, -107.8, 0, 1.35)
    L.put("saint", x, -107.8, -10 if x > 0 else 10, 1.95, 1.10 * 1.35, keep=0)
for z in (-64, -76, -88):
    L.put("brazier", 4.4, z, 0, 1.15)
    L.put("brazier", -4.4, z - 6, 0, 1.15)
L.put("tomb_1", 11.4, -70.5, 90)
L.put("tomb_2", 11.6, -82.8, 84)
L.put("tomb_1", -11.4, -90.0, 90)
L.put("rubble_1", 10.6, -76.6, 70)
L.put("rubble_1", -10.4, -78.5, 160)
L.put("rubble_2", -3.6, -73.4, 0)
L.put("rubble_3", 11.8, -92.4, 88)
L.put("rubble_2", 3.8, -84.0, 40)
L.put("rubble_4", -4.4, -93.0, 40)
L.put("pier_drum_1", -2.6, -67.4, 25)
L.put("pier_drum_2", 2.2, -79.4, 100)
L.put("pier_drum_1", -11.2, -66.4, 80)
for i, z in enumerate((-59.2, -67.2, -83.2, -99.2)):
    L.put(["banner_1", "banner_2"][i % 2], WX - 0.5, z, 270)
for x in (-10.4, 10.4):
    L.put("candle_floor", x, -108.4, 30, 1.3)
    L.put("candle_floor", x * 0.9, -109.2, 70, 1.0)
L.put("bone_heap", -11.6, -103.6, 40)
L.put("bone_heap", 11.4, -104.4, 80, 0.9)
L.anchor("altar", 0, -101.4, 0)
L.anchor("boss", 0, -97.0, 0)
L.anchor("way", 0, -90.4, 320)
L.put("lectern", 11.4, -64.6, 300)
L.anchor("lore_3", 11.4, -64.6, 300)
L.pack("nave_a", 0, -66, ["skeleton", "skeleton", "skeleton", "skeleton", "acolyte", "acolyte", "marksman"], 4.4)
L.pack("nave_b", 0, -82, ["brute", "brute", "marksman", "marksman", "bonestalker", "bonestalker", "bonestalker"], 4.6)
L.zone("nave", 0, -84, 32, 56)

# ---- what lies around

indoors = np.minimum.reduce([L.rect(0, 62, 26, 22), plaza, chapel, stairs, cloister, nave, L.rect(mx, mz, 12, 12)])
ways = np.minimum.reduce([road, west, east, south, westward, eastward])
steep = np.hypot(*np.gradient(L.h, 0.5))
wild = (indoors > 1.5) & (ways > 2.6) & (steep < 0.9) & (gorge > 1.5)
edge = smooth((rim + 13) / 12)
L.strew("crag", wild * smooth((rim + 10) / 4) * 0.8, 8.0, (0.8, 1.15), 0.5)
L.strew("tree", wild * (0.06 + 0.5 * edge) * smooth(L.noise(20) + 0.7), 4.4, (0.8, 1.25), 0.6)
L.strew("rock", wild * (0.03 + 0.30 * edge), 3.6, (0.6, 1.1), 0.5)
L.strew(["stump", "log", "roots"], wild * 0.05, 6.5, (0.8, 1.1), 0.5)
L.strew("stones", (indoors > 1.0) * (steep < 1.2) * 0.12, 4.0, (0.7, 1.2), 0.2)
L.strew("bush", wild * 0.20 * smooth(L.noise(14) + 0.5), 2.6, (0.7, 1.3), 0.2)
feet = L.feet()
outside = smooth(indoors / 0.8 + 0.5) * (ways > 0.6) * (steep < 1.2)
L.cover(MOSS, outside * smooth((1.3 - feet) / 1.1) * smooth(L.noise(3) + 0.6) * 0.75)
L.cover(DIRT, smooth(0.5 - indoors) * smooth((0.9 - feet) / 0.8) * smooth(L.noise(3) + 0.5) * 0.6)
# Thick where people look, thin where they only pass.
lived = smooth((13 - np.minimum(indoors, ways)) / 9)
straw = L.kinds[STRAW]
L.strew("sedge", outside * (feet < 1.0) * smooth(L.noise(7) + 0.7) * 0.5 * lived, 0.9, (0.6, 1.15), -9.0)
L.strew("sedge", outside * straw * smooth(L.noise(6) * 1.4 - 0.2) * (0.2 + 0.7 * lived), 1.2, (0.7, 1.2), 0.0)
L.strew("grass", outside * (feet < 1.5) * (0.05 + 0.6 * lived), 0.8, (0.8, 1.4), -9.0)
L.strew("grass", (np.abs(ways - 0.5) < 0.6) * (indoors > 0.4) * 0.7, 0.75, (0.7, 1.2), 0.0)
L.strew("grass", outside * (0.03 + 0.12 * lived + 0.6 * straw * (0.25 + 0.75 * lived)), 1.2, (0.8, 1.5), 0.0)
L.strew("grass", L.mask(garth, 0.5) * (0.12 + 0.6 * straw), 1.0, (0.7, 1.2), 0.0)
L.strew("sedge", L.mask(garth, 0.5) * ((feet < 0.9) * 0.4 + 0.25 * straw), 1.1, (0.6, 1.0), -9.0)
L.strew("scatter", (0.10 + 0.25 * smooth(4 - np.abs(indoors))) * (steep < 1.0), 2.8, (0.7, 1.3), -0.6)
L.strew("bones", (indoors < 14) * (steep < 0.8) * 0.02, 5.0, (0.8, 1.1), 0.2)
L.strew("slabs", L.mask(L.rect(0, -84, 11, 50), 0.5) * 0.5, 4.3, (0.8, 1.0), -2.0)
L.strew("slabs", L.mask(plaza + 1.5, 0.5) * 0.35, 4.3, (0.75, 1.0), -1.5)

# The map overrules the wilderness up to its rim.
L.hold = smooth((9 - rim) / 10)

if __name__ == "__main__":
    out = sys.argv[1]
    L.save(out, f"{out}/{L.name}.jpg")
