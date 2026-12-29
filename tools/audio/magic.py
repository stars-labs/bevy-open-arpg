"""Fire, frost and the breaking ground."""
from dsp import *
from listing import group, sound

BURNER = "176724"  # the burner of a hot-air balloon
TORCH = "244230"  # a big gas torch


def flame(name, start, seconds, seed, lo=70, hi=3000):
    """Burning gas, torn by the air."""
    x = band(clip(name, start, start + seconds), lo, hi)
    n = n_of(seconds)
    return x[:n] * wander(seconds, 12, seed, 0.35, 1)[: len(x)] * wander(seconds, 31, seed + 1, 0.6, 1)[: len(x)]


def rush(seconds, colour, strength, seed, q=0.9, slope=-3.0):
    """Moving air: noise with a colour (Hz) and a strength that follow curves."""
    f = curve(colour, n_of(seconds))
    x = noise(seconds, seed, slope)
    return (glide(x, f, q) + 0.4 * glide(x, f * 2.4, q)) * curve(strength, n_of(seconds))


def sparks(seconds, rate, seed, shape=None):
    """Cracks of burning wood at random moments, fewer and fewer. Rounded: as dry as they were recorded, a single one sounds like a fault."""
    shape = curve([(0, 1), (seconds * 0.4, 0.5), (seconds, 0.03)], n_of(seconds)) if shape is None else shape

    def one(r):
        return event("164471", int(r.integers(0, 45)), 0.05, r.uniform(0.5, 1.1)) * r.uniform(0.15, 1) ** 1.5

    return low(grains(seconds, rate, seed, one, shape), 6500)


def rubble(seconds, rate, seed, shape=None, size=1.0):
    """Falling pieces of stone, big and small."""

    def one(r):
        big = r.uniform(0, 1) ** 2
        x = event("369981", int(r.integers(0, 10)), 0.22, (1.9 - 1.0 * big) / size)
        return die(high(x, 90 / size), 0.2, 0.03 + 0.05 * big) * (0.12 + 0.88 * big)

    return grains(seconds, rate, seed, one, shape)


# --- fire ---------------------------------------------------------------------------


group("Fire")


@sound("fire_cast", 3, -23, pitch=0.06, reach=28, most=4, gap=0.04)
def fire_cast(n):
    light = onset(clip(("386385", "386379", "386380")[n], speed=(1.0, 0.85, 1.15)[n]), -14)
    light = die(high(light, 90), 0.4, 0.1)
    air = rush(0.55, [(0, 300), (0.07, (1500, 1300, 1700)[n]), (0.55, 380)], [(0, 0), (0.008, 0.5), (0.05, 1), (0.2, 0.4), (0.55, 0)], 3100 + n)
    body = flame(TORCH, 2.0 + n, 0.55, 3110 + n, 80, 1800) * curve([(0, 0), (0.01, 1), (0.12, 0.7), (0.55, 0)], n_of(0.55))
    puff = die(onset(clip(("EthnicLargeHand_hit_mp_1", "EthnicLargeHand_hit_mp_2", "EthnicLargeHand_hit_mp_3")[n], speed=0.75)), 0.25, 0.07)
    x = mix((light, 0, 0), (air, 0, -2), (body, 0, -3), (puff, 0, -5), (sparks(0.5, 40, 3120 + n), 0.04, -13))
    return within(drive(x, 4), "ruin", -21, 0.5)


@sound("fire_hit", 3, -20, pitch=0.06, reach=28, most=5, gap=0.03)
def fire_hit(n):
    burst = die(onset(clip("386380", speed=(1.0, 0.86, 1.14)[n])), 0.5, 0.09)
    boom = die(event("271979", (0, 1, 0)[n], 0.4, (1.0, 1.0, 0.85)[n]), 0.35, 0.08)
    drum = die(onset(clip(("BDrumNew_hit_v5_rr1_Sum", "BDrumNew_hit_v5_rr2_Sum", "BDrumNew_hit_v7_rr2_Sum")[n], speed=1.15)), 0.3, 0.07)
    lick = flame(BURNER, 0.5 + n, 0.6, 3210 + n, 160, 3800) * curve([(0, 0), (0.012, 1), (0.15, 0.45), (0.6, 0)], n_of(0.6))
    x = mix((burst, 0, 0), (boom, 0, -3), (drum, 0, -2), (lick, 0.004, -4), (sparks(0.5, 60, 3220 + n), 0.05, -12))
    return within(drive(snap(x, 2), 5), "ruin", -20, 0.6)


@sound("fire_blast", 3, -15, pitch=0.05, reach=44, most=4, gap=0.05)
def fire_blast(n):
    ball = die(onset(clip("251759", speed=(0.95, 1.1, 0.84)[n])), 1.4, 0.3, 0.12)
    burst = die(onset(clip("386380", speed=(0.75, 0.82, 0.68)[n])), 0.5, 0.12)
    drum = die(onset(clip(("BDrumNew_hit_v7_rr1_Sum", "bdrum_fff_rr1", "BDrumNew_hit_v7_rr2_Sum")[n], speed=(0.8, 0.9, 0.75)[n])), 0.6, 0.14)
    roar = flame(BURNER, 1.0 + n, 1.3, 3310 + n, 90, 2600) * curve([(0, 0), (0.03, 1), (0.25, 0.6), (1.3, 0)], n_of(1.3))
    x = mix((ball, 0, 0), (burst, 0, -2), (drum, 0, -2), (roar, 0.02, -7), (sparks(1.1, 45, 3320 + n), 0.12, -15))
    return within(drive(snap(x, 2), 6), "ruin", -17, 1.0)


@sound("fire_ring", 2, -19, pitch=0.04, reach=36, most=3, gap=0.08)
def fire_ring(n):
    long = 0.95
    grow = [(0, 0), (0.012, 0.6), (0.09, 1), (0.35, 0.5), (long, 0)]
    air = rush(long, [(0, 170), (0.1, (900, 1050)[n]), (0.4, 1500), (long, 500)], grow, 3400 + n, 0.8)
    wall = flame(BURNER, 2.0 + n, long, 3410 + n, 70, 2400) * curve(grow, n_of(long))
    edge = flame("387924", 3.0 + n, long, 3420 + n, 300, 7000) * curve([(0, 0), (0.15, 1), (0.5, 0.4), (long, 0)], n_of(long))
    light = die(onset(clip(("386380", "386379")[n], speed=0.75)), 0.4, 0.12)
    x = mix((light, 0, -1), (air, 0, 0), (wall, 0, 0), (edge, 0, -6), (sparks(0.8, 50, 3430 + n), 0.1, -15))
    return within(drive(x, 5), "ruin", -19, 0.8)


@sound("pyre", 2, -15, pitch=0.04, reach=44, most=3, gap=0.08)
def pyre(n):
    long = 1.7
    split = die(band(onset(clip("321143", speed=0.8 + 0.1 * n)), 150, 5000), 0.5, 0.12)
    ball = die(onset(clip("251759", speed=(0.8, 0.88)[n])), 1.2, 0.25, 0.1)
    drum = die(onset(clip(("bdrum_fff_rr1", "bdrum_fff_rr2")[n], speed=0.8)), 0.7, 0.16)
    hold = curve([(0, 0), (0.05, 1), (0.6, 0.85), (1.1, 0.4), (long, 0)], n_of(long))
    pillar = flame(BURNER, 1.0 + 2 * n, long, 3510 + n, 60, 5000) * hold
    deep = flame("387924", 4.0 + 3 * n, long, 3520 + n, 45, 400) * hold
    draught = rush(long, [(0, 200), (0.2, 700), (0.7, 1100), (long, 400)], [(0, 0), (0.1, 1), (0.7, 0.6), (long, 0)], 3530 + n)
    x = mix((split, 0, -3), (ball, 0, 0), (drum, 0, -1), (pillar, 0.01, -2), (deep, 0.01, -3), (draught, 0, -7), (sparks(1.5, 50, 3540 + n), 0.15, -15))
    return within(drive(snap(x, 2), 6), "ruin", -18, 1.0)


@sound("fall", 2, -21, pitch=0.04, reach=40, most=3, gap=0.06, soft=True)
def fall_(n):
    """A burning rock comes down: nearer, lower, louder, then nothing: its impact is another sound."""
    long = 0.9
    near = curve([(0, 0), (0.25, 0.12), (0.6, 0.42), (0.86, 1), (long, 1)], n_of(long)) ** 1.3
    howl = rush(long, [(0, (1900, 1650)[n]), (0.5, 1150), (0.8, 560), (long, 420)], [(0, 1), (long, 1)], 3600 + n, 3.2) * near
    fire = tape(flame(BURNER, 0.5 + 2 * n, 1.4, 3610 + n, 60, 3500), curve([(0, 1.45), (0.5, 1.2), (0.8, 0.85), (long, 0.75)]))
    fire = np.pad(fire, (0, max(0, n_of(long) - len(fire))))[: n_of(long)] * near
    weight = rush(long, [(0, 150), (long, 62)], [(0, 1), (long, 1)], 3620 + n, 1.2, -6) * near**1.5
    crack = sparks(long, 60, 3630 + n, near)
    return fade(mix((howl, 0, 0), (fire, 0, 0), (weight, 0, -1), (crack, 0, -13)), 0.01, 0.008)


@sound("comet", 2, -14, pitch=0.03, reach=60, most=2, gap=0.1)
def comet(n):
    long = 2.6
    hit = die(band(onset(clip("321143", speed=(0.7, 0.62)[n])), 120, 7000), 0.8, 0.2)
    ball = die(onset(clip("251759", speed=(0.74, 0.68)[n])), 2.0, 0.45, 0.15)
    work = die(onset(clip("109746", speed=(0.7, 0.8)[n])), 1.6, 0.4)
    drum = die(onset(clip(("bdrum_fff_rr2", "bdrum3_fff_rr1")[n], speed=0.62)), 1.2, 0.3)
    deep = thump((41, 37)[n], 1.1, 0.25, 2.6, 0.05, 2.0)
    earth = rumble(2.2, 3750 + n, 28, 100) * curve([(0, 0), (0.01, 1), (0.4, 0.6), (2.2, 0)], n_of(2.2))
    stones = rubble(1.9, 26, 3710 + n, curve([(0, 0.5), (0.2, 1), (0.9, 0.35), (1.9, 0.02)]), 1.5)
    dust = rush(1.8, [(0, 900), (0.4, 2400), (1.8, 700)], [(0, 0), (0.12, 1), (0.7, 0.35), (1.8, 0)], 3720 + n)
    burn = flame(BURNER, 1.0 + 2 * n, 2.2, 3730 + n, 80, 2200) * curve([(0, 0), (0.06, 1), (0.6, 0.5), (2.2, 0)], n_of(2.2))
    x = mix(
        (hit, 0, 0), (ball, 0, 0), (work, 0, -4), (drum, 0, -1), (deep, 0.004, -6), (earth, 0, -3),
        (stones, 0.12, -7), (dust, 0.08, -14), (burn, 0.03, -8), (sparks(2.0, 40, 3740 + n), 0.3, -18), seconds=long,
    )  # fmt: skip
    return within(drive(snap(x, 2), 7), "crypt", -16, 1.6)


@sound("flame", 2, -27, pitch=0.06, reach=26, most=3, gap=0.06, soft=True)
def flame_(n):
    long = 0.46
    breath = [(0, 0), (0.05, 1), (0.22, 0.75), (long, 0)]
    a = flame((BURNER, TORCH)[n], (3.0, 7.0)[n], long, 3800 + n, 110, 4500) * curve(breath, n_of(long))
    b = rush(long, [(0, 420), (0.1, 1100), (long, 600)], breath, 3810 + n)
    return mix((a, 0, 0), (b, 0, -4), (sparks(0.4, 40, 3820 + n), 0.03, -16))


# --- frost ----------------------------------------------------------------------------

SHARDS = "glass_break", "glass_break3", "glass_break4", "glass_break5", "glass_break6", "glass_break8"


def ice(r, which=None, speed=None):
    """One crack in thick ice."""
    k = int(r.integers(0, 14)) if which is None else which
    return high(event("342546", k, 0.16, speed or r.uniform(0.6, 1.0)), 250)


def spike(r, long=0.09):
    """A spear of ice that shoots up: a crack, a hiss that rises, a glassy tip."""
    hiss = rush(long, [(0, 1500), (long * 0.6, r.uniform(4500, 7000)), (long, 7500)], [(0, 0.3), (long * 0.5, 1), (long, 0)], int(r.integers(1 << 30)), 1.6, 0)
    tip = r.uniform(2100, 3900)
    ping = ring([(tip, 0.05, 0), (tip * 1.51, 0.04, -3), (tip * 2.27, 0.03, -6)], 0.2, int(r.integers(1 << 30)))
    return mix((ice(r), 0, 0), (hiss, 0, -5), (ping, long * 0.5, -13))


group("Frost")


@sound("frost_burst", 2, -18, pitch=0.05, reach=34, most=3, gap=0.06)
def frost_burst(n):
    r, x = dice(4000 + n), blank(1.3)
    ground = die(onset(clip(("406073", "406071")[n], speed=0.7)), 0.4, 0.1)
    drum = die(onset(clip(("EthnicLargeMallet_hit_ff_1", "EthnicLargeHand_hit_ff_2")[n], speed=0.9)), 0.3, 0.08)
    lay(x, even(ground), 0, 0)
    lay(x, even(drum), 0, -2)
    lay(x, even(die(high(clip("405634", speed=0.8), 300), 0.5, 0.15)), 0, -5)
    at = 0.0
    for k in range(9):
        lay(x, even(spike(r, r.uniform(0.06, 0.1))), at, -2 - 0.7 * k + r.uniform(-2, 1))
        lay(x, even(band(ice(r, speed=r.uniform(0.32, 0.48)), 200, 2600)), at, -1 - 0.7 * k + r.uniform(-3, 1))
        at += r.uniform(0.022, 0.05)
    lay(x, even(die(high(clip(SHARDS[3 + n], speed=0.8), 900), 0.9, 0.2)), 0.05, -5)
    lay(x, even(die(high(clip(SHARDS[1 + n], speed=0.62), 700), 0.9, 0.22)), 0.17, -8)
    cold = rush(1.1, [(0, 5000), (0.3, 8000), (1.1, 3500)], [(0, 0), (0.05, 1), (0.35, 0.3), (1.1, 0)], 4010 + n, 0.8, 0)
    lay(x, even(cold), 0.02, -17)
    return within(drive(snap(x, 2), 4), "ruin", -18, 0.9)


@sound("frost_hit", 3, -21, pitch=0.07, reach=26, most=5, gap=0.03)
def frost_hit(n):
    r = dice(4100 + n)
    drum = die(onset(clip(("HDrumS_HitMuted_v3_rr1_Sum", "HDrumS_HitMuted_v3_rr2_Sum", "HDrumL_HitMuted_v3_rr1_Sum")[n], speed=(0.95, 0.88, 1.2)[n])), 0.16, 0.038)
    lump = die(onset(clip(("406071", "406073", "406071")[n], speed=(1.0, 1.1, 0.85)[n])), 0.22, 0.05)
    crack = ice(r, (0, 5, 1)[n], (0.8, 0.9, 0.75)[n])
    shards = die(high(clip(SHARDS[(0, 2, 4)[n]], speed=r.uniform(0.75, 0.95)), 1200), 0.45, 0.09)
    x = mix((drum, 0, -2), (lump, 0, -2), (crack, 0, 0), (shards, 0.003, -4))
    return within(drive(snap(x, 2), 4), "ruin", -19, 0.5)


# --- ground ---------------------------------------------------------------------------------


group("Ground")


@sound("quake", 3, -15, pitch=0.05, reach=48, most=3, gap=0.06)
def quake(n):
    slam = die(onset(clip(("bdrum_muted_fff_rr1", "bdrum_fff_rr1", "bdrum_muted_fff_rr2")[n], speed=(0.8, 0.85, 0.7)[n])), 0.8, 0.18)
    slab = die(high(event("369981", (0, 3, 2)[n], 0.5, (0.72, 0.8, 0.66)[n]), 60), 0.45, 0.1)
    split = die(band(onset(clip("321143", speed=(0.75, 0.9, 0.68)[n])), 160, 5500), 0.5, 0.1)
    deep = thump((48, 52, 45)[n], 0.6, 0.13, 2.4, 0.035, 2.0)
    stones = rubble(0.8, 28, 4310 + n, curve([(0, 0.4), (0.12, 1), (0.45, 0.35), (0.8, 0)]), 1.25)
    dust = rush(0.9, [(0, 700), (0.2, 1800), (0.9, 500)], [(0, 0), (0.06, 1), (0.3, 0.35), (0.9, 0)], 4320 + n)
    low_ = rumble(0.9, 4330 + n) * curve([(0, 0), (0.01, 1), (0.2, 0.5), (0.9, 0)], n_of(0.9))
    x = mix((slam, 0, 0), (slab, 0, -2), (split, 0, -1), (deep, 0.003, -9), (low_, 0, -5), (stones, 0.08, -8), (dust, 0.03, -14))
    return within(drive(snap(x, 2), 6), "ruin", -17, 0.9)


@sound("fissure", 2, -17, pitch=0.05, reach=40, most=3, gap=0.06)
def fissure(n):
    """The ground tears open along a line, in about a sixth of a second."""
    r, x = dice(4400 + n), blank(1.4)
    lay(x, even(die(onset(clip(("bdrum_muted_ff_rr1", "bdrum_muted_fff_rr1")[n], speed=0.85)), 0.6, 0.14)), 0, 0)
    for k in range(11):
        at = 0.17 * (k / 10) ** 0.8
        piece = event("369981", int(r.integers(0, 9)), 0.2, r.uniform(0.75, 1.25))
        lay(x, even(die(high(piece, 120), 0.2, 0.045)), at, r.uniform(-7, -2))
        snap_ = event(("403642", "403645", "403644", "403643")[k % 4], 0, 0.1, r.uniform(0.45, 0.7))
        lay(x, even(die(band(snap_, 300, 6000), 0.1, 0.02)), at + r.uniform(0, 0.01), r.uniform(-9, -4))
    lay(x, even(die(band(clip("321143", 0.05, speed=0.8), 150, 5000), 0.6, 0.14)), 0.05, -4)
    lay(x, even(rush(0.5, [(0, 90), (0.18, 190), (0.5, 60)], [(0, 0), (0.15, 1), (0.5, 0)], 4410 + n, 1.0, -6)), 0, -3)
    lay(x, even(rubble(0.7, 34, 4420 + n, curve([(0, 1), (0.35, 0.4), (0.7, 0)]))), 0.16, -8)
    return within(drive(snap(x, 2), 6), "ruin", -18, 0.8)


@sound("verdict", 1, -14, pitch=0.02, reach=60, most=1, gap=0.3)
def verdict(n):
    """The blade comes down for 0.2 s, then it stands in the stone and rings."""
    x, at = blank(3.2), 0.2
    down = rush(0.21, [(0, 2600), (0.12, 1700), (0.21, 500)], [(0, 0.05), (0.14, 0.6), (0.2, 1), (0.21, 0.9)], 4500, 1.8)
    lay(x, even(down), 0, -3)
    lay(x, even(tape(clip("324410", 0.35, 0.8, a=0.1), 0.5)[: n_of(0.21)]), 0, -12)  # a long knife along a steel
    lay(x, even(die(onset(clip("bdrum_fff_rr2", speed=0.6)), 1.4, 0.32)), at, 0)
    lay(x, even(thump(38, 0.9, 0.2, 2.8, 0.05, 2.0)), at + 0.003, -7)
    lay(x, even(rumble(1.8, 4530, 28, 100) * curve([(0, 0), (0.01, 1), (0.4, 0.5), (1.8, 0)], n_of(1.8))), at, -5)
    lay(x, even(die(band(onset(clip("321143", speed=0.66)), 130, 6000), 0.8, 0.17)), at, 0)
    lay(x, even(die(high(event("369981", 0, 0.6, 0.55), 50), 0.6, 0.16)), at, -3)
    for name, speed, tau, gain in (("386119", 0.36, 0.5, -3), ("386108", 0.3, 0.6, -8), ("gong_smack_low_1", 0.8, 0.8, -7), ("BrakeDrum1_Hammer_v3_rr1_Mid", 0.33, 0.7, -8)):
        lay(x, even(die(high(onset(clip(name, speed=speed)), 110), 2.8, tau)), at, gain)
    lay(x, even(rubble(1.6, 26, 4510, curve([(0, 0.6), (0.2, 1), (0.8, 0.3), (1.6, 0)]), 1.4)), at + 0.1, -8)
    lay(x, even(rush(1.5, [(0, 800), (0.3, 2000), (1.5, 500)], [(0, 0), (0.1, 1), (0.5, 0.3), (1.5, 0)], 4520)), at + 0.04, -15)
    return within(drive(snap(x, 2), 6), "crypt", -15, 1.8)
