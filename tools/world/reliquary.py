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
L.cover(COBBLES, L.mask(L.rect(0, 62, 15, 17, 0, 3), 1.6, 1.4) * 0.7)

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
L.road([(-60, -12), (-72, -18)], 3.6, DIRT, MUD)
L.road([(38, 10), (42, 20), (56, 30), (72, 34)], 3.4, DIRT)
L.wet(L.mask(road - 1.8, 1.5) * smooth(-L.noise(5) * 1.5 + 0.05), 0.9)
L.wet(L.mask(west - 1.5, 2) * smooth(-L.noise(5) * 1.4 + 0.2), 1.0)

for z in (-12.2, -51.8):
    pass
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
L.put("campfire", 0.5, 63.5)
L.put("tent", -8.2, 65.5, 62)
L.put("tent", -7.2, 58.6, 118)
L.put("cart", 8.6, 66.2, 205)
L.put("stores_1", 10.6, 62.5, 40)
L.put("stores_2", 11.0, 57.4, 95)
L.put("stores_3", -10.6, 54.0, 10)
L.put("log_1", 2.8, 65.0, 60)
L.put("log_1", -1.9, 65.4, -48, 0.9)
L.put("well", 6.6, 55.8)
L.put("lamp_post", -4.4, 53.6, 180)
L.put("lamp_post", 4.6, 53.6, 0)
L.put("brazier", 9.8, 53.2)
L.put("rubble_2", -11.6, 69.4, 30)
L.put("rubble_3", 11.4, 70.4, 80)
L.put("rubble_4", 11.6, 53.2, 80)
L.anchor("spawn", 0.5, 68.0, 180)
L.anchor("merchant", 8.4, 60.4, 230)
L.anchor("well", 6.6, 55.8)
L.anchor("camp", 0, 62)
L.zone("camp", 0, 62, 30, 26)

# ---- the road above the gorge

L.wall(-11.6, 49, -12.6, 41, ["parapet", "parapet"])
L.put("wall_block_low", -11.4, 49.6)
L.put("parapet", -14.0, 35.6, 84)
L.put("parapet", -13.6, 27.6, 98)
L.put("blocks_1", -13.0, 38.4, 20)
L.put("blocks_2", -12.4, 31.4, 70)
L.put("scatter", -10.6, 38.0)
for x, z, t in ((-15.4, 46.5, 100), (-17.8, 38, 80), (-17.2, 30, 95), (-19, 21.5, 60), (-24, 51.5, 170), (-34, 22, 20)):
    L.put("crag", x, z, t, 0.8, -5.6, keep=0)
L.put("lamp_post", -1.6, 45.6, 150)
L.put("lamp_post", -3.0, 27.4, 200)
L.put("plinth", 4.0, 37.2, -20)
L.put("candles_1", 3.4, 38.4)
L.put("candles_2", 4.9, 38.2, 40, 0.8)
L.put("wall_ruined", 7.6, 36.0, 68)
L.put("wall_fall_1", 8.4, 32.2, 74)
L.put("rubble_1", 6.4, 33.0, 10)
L.put("cart", -2.4, 32.4, 330)
L.put("stores_1", 0.6, 30.8, 80)
L.put("bones_1", -4.6, 37.8)
L.put("bones_2", -7.8, 28.6)
L.anchor("shrine_road", 4.0, 37.2)
L.pack("road_a", -5.6, 36.0, ["skeleton", "skeleton", "skeleton"], 2.4)
L.pack("road_b", -5.0, 24.6, ["skeleton", "skeleton", "bonestalker", "acolyte"], 3.0)

# ---- the crossing

L.put("dais", 0, 1, 0, 0.9, 0.0, keep=3)
L.put("plinth", 0, 1, 0, 1.15, 0.32)
for k in range(4):
    a = math.radians(45 + 90 * k)
    L.put("brazier", 6.6 * math.cos(a), 1 - 6.6 * math.sin(a), 45 + 90 * k, 1.1)
L.wall(-12, -9.4, -4, -9.4, ["wall_window_ruined", "wall_ruined"])
L.wall(4, -9.4, 12, -9.4, ["wall_ruined", "wall_window_ruined"])
for x in (-4.6, 4.6):
    L.put("wall_block", x, -9.6, 0, 1.0)
    L.put("firebowl", x * 1.12, -6.6, 0, 0.8)
L.put("wall_block", -12.4, -9.4)
L.put("wall_block", 12.4, -9.4)
L.wall(12.4, -9.4, 12.4, -5.4, ["wall_fall_1"])
L.wall(12.4, 6.6, 12.4, 14.6, ["wall_low", "wall_fall_2"])
L.put("pier_broken_2", 12.2, 5.6)
L.put("pier_broken_1", 12.2, -3.6)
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
L.anchor("statue", 0, 1)
L.pack("crossing", 2.0, -3.0, ["skeleton", "skeleton", "acolyte", "acolyte", "marksman"], 4.0)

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
        if abs(z - np.interp(x, [-48, -36, -25], [-5, -2, 1])) < 3.4 or math.hypot(x + 50, z + 6) < 9.5 or z > 17 or R.random() < 0.12:
            continue
        tilt = R.normal(0, 7)
        L.put("grave", x, z, 90 + tilt, R.uniform(0.95, 1.2))
        if R.random() < 0.18:
            L.put("candles", x + 0.7, z + R.uniform(-0.3, 0.3), R.uniform(0, 360), 0.7, keep=0)
for x, z, t in ((-31, 9, 12), (-39, 12.5, -8), (-33.5, -14.5, 80)):
    L.put("tomb", x, z, t)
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
L.anchor("cache", mx, mz - 1.4, 0)
L.anchor("lore_1", -30, 4.6, 0)
L.pack("field_a", -32, -3, ["skeleton", "skeleton", "bonestalker"], 3.0)
L.pack("field_b", -44, 6, ["bonestalker", "bonestalker", "marksman"], 3.0)
L.pack("cache", mx + 1, mz + 2, ["brute", "skeleton", "skeleton", "acolyte"], 3.0)
L.zone("ossuary", -45, -1, 46, 46)
L.anchor("rift", -60, 13)
L.anchor("gate_west", -70, -17)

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
    L.put(["pier", "pier_broken_1", "pier", "pier_broken_2"][i], x, -3.4, 0, 0.72)
    L.put(["pier_stump", "pier_broken_3", "pier_stump", "pier_broken_1"][i], x, 5.4, 0, 0.72)
L.put("dais", 47.6, 1, 0, 0.62, 0.0, keep=2.5)
L.put("candles", 45.6, -0.8)
L.put("candles", 45.8, 3.0, 50)
L.put("candles", 49.6, 1.0, 20, 1.2)
L.put("firebowl", 30.8, 1.0, 0, 0.0001, 0, keep=0)
L.props.pop()
L.put("rubble_1", 37.2, 7.6, 15)
L.put("rubble_3", 30.6, -6.2, 5)
L.put("rubble_2", 25.2, 8.0, 80)
L.put("pier_drum_1", 35.6, 1.8, 70, 0.72)
L.put("banner_1", 26, -7.45)
L.put("banner_2", 42, -7.45)
L.anchor("fortune", 47.6, 1, 270)
L.anchor("vault", 41, -5.6, 0)
L.anchor("lore_2", 33, -5.9, 0)
L.pack("chapel_a", 30, 1, ["acolyte", "acolyte", "skeleton", "skeleton"], 3.0)
L.pack("chapel_b", 42, 2, ["marksman", "marksman", "bonestalker", "bonestalker"], 3.0)
L.zone("chapel", 37, 1, 32, 20)
L.anchor("gate_east", 70, 34)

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
L.anchor("weapon_shrine", 0, -36, 0)
L.anchor("sanctum", 0, -36, 0)
L.anchor("storm", 17.6, -36, 270)
L.pack("sanctum", 0, -39, ["vhal", "skeleton", "skeleton", "acolyte"], 4.0)
L.zone("cloister", 0, -36, 44, 40)

# ---- the round door

L.wall(-W, N, -7, N, ["wall_window", "wall", "wall_window", "wall"], bay=3.5)
L.wall(7, N, W, N, ["wall", "wall_window", "wall", "wall_window"], bay=3.5)
for x in (-5.6, 5.6):
    L.put("wall_block", x, N, 0, 1.35)
    L.put("pinnacle", x, N, 0, 1.2, 6.2, keep=0)
    L.put("plinth", x * 1.06, N + 3.2, 0, 1.1)
    L.put("firebowl", x * 1.75, N + 3.4, 0, 0.9)
L.put("wall_block", -W, N)
L.put("wall_block", W, N)
L.anchor("gate", 0, N, 0)
L.anchor("saint_left", -5.9, N + 3.2, 0)
L.anchor("saint_right", 5.9, N + 3.2, 0)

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
    L.put("candles", x, -108.4, 30, 1.3)
    L.put("candles", x * 0.9, -109.2, 70, 1.0)
L.put("bone_heap", -11.6, -103.6, 40)
L.put("bone_heap", 11.4, -104.4, 80, 0.9)
L.anchor("altar", 0, -101.4, 0)
L.anchor("boss", 0, -97.0, 0)
L.anchor("lore_3", 11.4, -64.6, 270)
for k in range(3):
    L.anchor(f"seal_{k + 1}", [-4.6, 0.0, 4.6][k], [-94.0, -90.6, -94.0][k])
L.pack("nave_a", 0, -66, ["skeleton", "skeleton", "skeleton", "acolyte", "acolyte"], 4.0)
L.pack("nave_b", 0, -82, ["brute", "marksman", "marksman", "bonestalker", "bonestalker"], 4.0)
L.zone("nave", 0, -84, 32, 56)

# ---- what lies around

indoors = np.minimum.reduce([L.rect(0, 62, 26, 22), plaza, chapel, cloister, nave, L.rect(mx, mz, 12, 12)])
ways = np.minimum.reduce([road, west, east, south])
steep = np.hypot(*np.gradient(L.h, 0.5))
wild = (indoors > 1.5) & (ways > 2.6) & (steep < 0.9) & (gorge > 1.5)
edge = smooth((rim + 13) / 12)
L.strew("crag", wild * smooth((rim + 10) / 4) * 0.8, 8.0, (0.8, 1.15), 0.5)
L.strew("tree", wild * (0.06 + 0.5 * edge) * smooth(L.noise(20) + 0.7), 4.4, (0.8, 1.25), 0.6)
L.strew("rock", wild * (0.03 + 0.30 * edge), 3.6, (0.6, 1.1), 0.5)
L.strew(["stump", "log", "roots"], wild * 0.05, 6.5, (0.8, 1.1), 0.5)
L.strew("stones", (indoors > 1.0) * (steep < 1.2) * 0.12, 4.0, (0.7, 1.2), 0.2)
L.strew("bush", wild * 0.20 * smooth(L.noise(14) + 0.5), 2.6, (0.7, 1.3), 0.2)
L.strew("grass", (indoors > 0.4) * (ways > 1.6) * (steep < 1.0) * (0.10 + 0.8 * L.kinds[STRAW]), 1.0, (0.8, 1.5), 0.0)
L.strew("grass", L.mask(garth, 0.5) * (0.08 + 0.5 * L.kinds[STRAW]), 1.1, (0.7, 1.2), 0.0)
L.strew("scatter", (0.10 + 0.25 * smooth(4 - np.abs(indoors))) * (steep < 1.0), 2.8, (0.7, 1.3), -0.6)
L.strew("bones", (indoors < 14) * (steep < 0.8) * 0.02, 5.0, (0.8, 1.1), 0.2)
L.strew("slabs", L.mask(L.rect(0, -84, 11, 50), 0.5) * 0.5, 4.3, (0.8, 1.0), -2.0)
L.strew("slabs", L.mask(plaza + 1.5, 0.5) * 0.35, 4.3, (0.75, 1.0), -1.5)

# The map overrules the wilderness up to its rim.
L.hold = smooth((9 - rim) / 10)

if __name__ == "__main__":
    out = sys.argv[1]
    L.save(out, f"{out}/{L.name}.jpg")
