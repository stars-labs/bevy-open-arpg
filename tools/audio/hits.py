"""Blades, claws, arrows and the bodies they meet."""
import numpy as np

from dsp import *
from listing import group, sound

CRACKS = 403642, 403645, 403644, 403643  # wood and bones, broken close to the microphone
KNOCKS = 422333, 422325, 422332, 422330, 422343, 422316  # hollow things
SNAPS = 13871, 13873, 13872, 13887  # short, hard blows
SWORDS = 326795, 326841, 326800, 326850, 326838, 326782, 326848, 326851


def air(seconds, low_f, top_f, end_f, seed, q=1.3, peak=0.45, slope=-3.0):
    """The air behind something fast: noise whose colour rises to the fastest moment and falls behind it."""
    t = np.linspace(0, 1, n_of(seconds))
    f = np.interp(t, [0, peak, 1], np.log([low_f, top_f, end_f]))
    f = np.exp(uniform_filter1d(f, len(t) // 6, mode="nearest"))
    n = noise(seconds, seed, slope)
    y = glide(n, f, q) + 0.45 * glide(n, f * 2.3, q * 1.4) + 0.12 * glide(n, f * 5.1, 1.0)
    e = np.where(t < peak, (t / peak) ** 2.2, ((1 - t) / (1 - peak)) ** 1.7)
    rough = 1 + 0.35 * low(noise(seconds, seed + 1), 55, 1)
    return y * e * rough


def swish(number, which, seconds, speed, top=9000):
    """A recorded stroke through the air, slowed to the size of the weapon."""
    t = events(number, below=-14, gap=0.15)[which]
    x = clip(number, max(0, t - 0.09), t + 0.25, a=0.03, b=0.12)
    return high(low(tape(x, speed), top), 130)[: n_of(seconds)]


group("Blades and bodies")


@sound("swing_light", 4, -27, pitch=0.07, reach=20, most=4, gap=0.04)
def swing_light(n):
    r = dice(1100 + n)
    long = r.uniform(0.27, 0.32)
    edge = air(long, 420, r.uniform(1350, 1750), 600, 1110 + n)
    weight = air(long, 150, r.uniform(300, 380), 170, 1120 + n, q=1.0, slope=-5)
    real = swish(*((60002, 0), (427823, 0), (60007, 0), (72189, 0))[n], long, r.uniform(0.78, 0.92))
    blade = ring([(2150, 0.10, -6), (3480, 0.09, -3), (5230, 0.07, -5), (7900, 0.05, -10)], long, n) * curve([(0, 0), (long * 0.45, 1), (long, 0)])
    return mix((edge, 0, 0), (weight, 0, -5), (real, 0.02, -3), (blade, 0, -25))


@sound("swing_heavy", 3, -24, pitch=0.06, reach=24, most=3, gap=0.05)
def swing_heavy(n):
    r = dice(1200 + n)
    long = r.uniform(0.44, 0.52)
    edge = air(long, 260, r.uniform(820, 1000), 330, 1210 + n, q=1.2, peak=0.5)
    weight = air(long, 90, r.uniform(190, 230), 100, 1220 + n, q=1.4, peak=0.5, slope=-6)
    foam = low(tape(clip(367182, 0.12, 0.6, a=0.05, b=0.2), r.uniform(0.8, 1.0)), 2500)
    real = swish(*((60004, 0), (398608, 0), (60013, 0))[n], long, r.uniform(0.55, 0.65), 6000)
    return mix((edge, 0, 0), (weight, 0, -2), (foam, 0.08, -6), (real, 0.05, -4))


@sound("claw", 3, -25, pitch=0.07, reach=20, most=3, gap=0.04)
def claw(n):
    r, out = dice(1300 + n), blank(0.36)
    for k in range(3):  # three talons, one behind the other
        long = r.uniform(0.13, 0.17)
        y = air(long, 900, r.uniform(2300, 3400), 1200, 1310 + 10 * n + k, q=2.2, peak=0.35)
        lay(out, even(y), k * r.uniform(0.022, 0.034), -k * 1.5)
    tear = high(event(389805, n, 0.14, 0.85, b=0.08), 1500)
    snap = high(swish(273843, n, 0.2, 0.9), 400)
    return mix((out, 0, 0), (tear, 0.045, -7), (snap, 0.0, -5))


@sound("hit_bone", 4, -20, pitch=0.06, reach=26, most=5, gap=0.03)
def hit_bone(n):
    r = dice(1400 + n)
    drum = ("EthnicLargeSticks_hit_fff_1", "EthnicLargeSticks_hit_f_1", "EthnicLargeHand_hit_f_2", "EthnicLargeSticks_hit_f_2")[n]
    body = die(onset(clip(drum, speed=r.uniform(1.0, 1.2))), 0.18, 0.05)
    blow = die(low(clip(SNAPS[n], speed=r.uniform(0.95, 1.1)), 2500), 0.16, 0.04)
    crack = die(high(event(CRACKS[n], 0, 0.3), 900), 0.26, 0.06, 0.04)
    knock = die(high(clip(KNOCKS[n], speed=r.uniform(0.9, 1.15)), 200), 0.18, 0.04)
    steel = die(high(clip(SWORDS[n], speed=r.uniform(0.86, 1.0)), 2600), 0.24, 0.03)
    mail = die(high(event(340534, 0, 0.3), 2500), 0.25, 0.06)
    x = mix((body, 0, 0), (blow, 0, -3), (knock, 0.001, -4), (crack, 0.002, 0), (steel, 0, -7), (mail, 0.03, -15))
    return within(drive(snap(x, 2, -1), 6), "ruin", -19, 0.45)


@sound("hit_cloth", 4, -20, pitch=0.06, reach=26, most=5, gap=0.03)
def hit_cloth(n):
    r = dice(1500 + n)
    drum = ("HDrumL_HitMuted_v3_rr1_Sum", "HDrumL_HitMuted_v3_rr2_Sum", "HDrumL_HitMuted_v2_rr1_Sum", "HDrumL_HitMuted_v2_rr2_Sum")[n]
    skin = die(onset(clip(drum, speed=r.uniform(1.05, 1.25))), 0.2, 0.055)
    fell = event((346695, 346694, 346695, 187136)[n], 0, 0.25, (1.15, 1.2, 0.95, 0.9)[n])
    slap = die(band(event((389999, 321810, 326954, 389999)[n], 0, 0.25, (0.9, 0.8, 0.72, 0.75)[n]), 250, 3600), 0.18, 0.04)
    slit = die(high(event((389805, 415202, 389805, 133440)[n], (3, 0, 1, 1)[n], 0.16, r.uniform(0.9, 1.1)), 1800), 0.13, 0.035)
    soft = die(band(event(411743, n, 0.2, 0.8), 300, 2600), 0.15, 0.04)
    x = mix((skin, 0, 0), (die(low(fell, 1800), 0.2, 0.06), 0, -2), (slap, 0.001, 0), (slit, 0.002, -5), (soft, 0.006, -8))
    return within(drive(snap(x, 2, -1), 6), "ruin", -22, 0.4)


@sound("hit_armour", 4, -19, pitch=0.06, reach=28, most=5, gap=0.03)
def hit_armour(n):
    r = dice(1600 + n)
    drum = ("EthnicLargeMallet_hit_ff_1", "EthnicLargeMallet_hit_ff_2", "EthnicLargeHand_hit_ff_1", "EthnicLargeMallet_hit_f_1")[n]
    body = die(onset(clip(drum, speed=r.uniform(0.85, 1.0))), 0.22, 0.055)
    dent = die(high(onset(clip(("metal_hit5", "metal_hit7", "metal_hit1", "metal_hit10")[n], speed=(1.1, 1.15, 1.3, 1.0)[n])), 260), 0.3, 0.06)
    plate = die(high(clip((386114, 386113, 386214, 386219)[n], speed=(0.62, 0.7, 0.55, 0.8)[n]), 350), 0.34, 0.06)
    blade = die(high(clip(SWORDS[4 + n], speed=r.uniform(0.82, 0.95)), 1800), 0.3, 0.05)
    mail = die(high(event(340552, 0, 0.3), 2000), 0.25, 0.07)
    x = mix((body, 0, 0), (dent, 0, -1), (plate, 0, -3), (blade, 0.001, -5), (mail, 0.035, -15))
    return within(drive(snap(x, 2, -1), 6), "ruin", -19, 0.55)


@sound("hit_crit", 2, -17, pitch=0.05, reach=32, most=3, gap=0.05)
def hit_crit(n):
    r = dice(1700 + n)
    split = high(event((174941, 234235)[n], 0, 0.14), 900)
    snap_ = die(high(event(CRACKS[n + 1], 0, 0.3, 0.8), 1200), 0.2, 0.045)
    whip = die(onset(clip(("slapstick_rr2", "slapstick_rr1")[n], speed=0.85)), 0.2, 0.05)
    sing = die(high(clip(SWORDS[(6, 4)[n]], speed=(1.12, 1.2)[n]), 3000), 0.6, 0.12)
    deep = die(onset(clip(("BDrumNew_hit_v7_rr1_Sum", "bdrum_muted_fff_rr1")[n], speed=(0.95, 0.85)[n])), 0.42, 0.1)
    x = mix(
        (deep, 0.001, 0),
        (thump(r.uniform(62, 70), 0.36, 0.09, 2.6, 0.026), 0.003, -6),
        (whip, 0, -1),
        (split, 0, -2),
        (snap_, 0.001, -4),
        (sing, 0, -8),
    )
    return within(drive(snap(x, 3, -1), 6), "ruin", -15, 0.9)


@sound("hit_hero", 4, -20, pitch=0.06, most=3, gap=0.05)
def hit_hero(n):
    r = dice(1800 + n)
    drum = ("Cajon_hit3_f_rr1", "HDrumL_HitMuted_v2_rr1_Sum", "Cajon_hit1_f_rr2", "HDrumL_HitMuted_v3_rr2_Sum")[n]
    body = die(low(onset(clip(drum, speed=r.uniform(0.85, 1.0))), 1800), 0.24, 0.065)
    dull = die(low(clip((13857, 13889, 13891, 13867)[n], speed=r.uniform(0.75, 0.9)), 1700), 0.26, 0.06)
    plate = die(band(onset(clip(("metal_hit7", "metal_hit5", "metal_hit10", "metal_hit3")[n], speed=0.75)), 220, 2400), 0.24, 0.045)
    mail = die(band(event(340534, 0, 0.3, 0.8), 1500, 6000), 0.2, 0.05)
    x = mix((body, 0, 0), (dull, 0, -2), (plate, 0.001, -3), (mail, 0.02, -14))
    return within(drive(snap(low(x, 5200, 1), 2, -1), 6), "ruin", -22, 0.4)


@sound("ward_hit", 2, -21, pitch=0.06, reach=28, most=3, gap=0.05)
def ward_hit(n):
    r = dice(1900 + n)
    base = (392, 349)[n]  # a cracked glass bell under tension: its partials bend down after the blow
    bend = lambda f: tone(f * (1 + 0.05 * np.exp(-np.arange(n_of(0.7)) / SR / 0.05)), phase=r.uniform(0, 6))
    shell = sum(db(g) * bend(base * k) * fall(0.7, tau) for k, tau, g in ((1, 0.2, 0), (2.32, 0.16, -3), (3.86, 0.12, -5), (5.13, 0.1, -8), (7.9, 0.07, -11), (11.3, 0.05, -14)))
    glass = die(high(clip((255654, 255619)[n], speed=(0.7, 0.8)[n]), 500), 0.6, 0.12)
    hum = band(noise(0.6, 1910 + n), 500, 2400) * fall(0.6, 0.12, 0.02) * (1 + 0.8 * np.sin(np.arange(n_of(0.6)) / SR * 2 * np.pi * 31))
    soft = die(onset(clip(("EthnicLargeHand_hit_mp_1", "EthnicLargeHand_hit_mp_2")[n])), 0.22, 0.06)
    x = mix((soft, 0, 0), (fade(shell, 0.001, 0.2), 0, -2), (glass, 0, -7), (hum, 0.004, -12))
    return within(drive(snap(x, 3), 3), "ruin", -17, 0.8)


@sound("bones_fall", 4, -22, pitch=0.06, reach=28, most=4, gap=0.05)
def bones_fall(n):
    r, x = dice(2000 + n), blank(1.5)
    long = r.uniform(0.85, 1.15)
    lay(x, even(die(onset(clip(("Cajon_hit2_f_rr1", "EthnicLargeHand_hit_mp_3", "Cajon_hit2_f_rr2", "EthnicLargeHand_hit_mp_4")[n])), 0.2, 0.05)), 0.0, -1)  # the ribcage in its mail
    lay(x, even(die(low(clip(SNAPS[n], speed=0.8), 2200), 0.25, 0.07)), 0.0, -3)
    lay(x, even(die(high(event(340534, 0, 0.4, 0.9), 1200), 0.35, 0.1)), 0.02, -11)
    lay(x, even(die(high(event(CRACKS[n], 0, 0.4, 0.9), 700), 0.4, 0.12)), 0.01, -6)
    for _ in range(int(r.integers(15, 20))):  # then the long bones, over each other, fewer and fewer
        at = 0.05 + long * r.beta(1.1, 2.4)
        bone = clip(KNOCKS[r.integers(0, 6)], speed=r.uniform(0.75, 1.75))
        bone = die(high(bone, 220), 0.16, r.uniform(0.018, 0.045))
        lay(x, even(bone), at, r.uniform(-15, -5) - 6 * at / long)
    at, step, gain = r.uniform(0.28, 0.4), r.uniform(0.15, 0.19), -6.0  # and the skull, which bounces
    skull = die(clip((422330, 422333, 422316, 422332)[n], speed=r.uniform(0.6, 0.72)), 0.2, 0.05)
    while step > 0.03:
        lay(x, even(skull), at, gain)
        at, step, gain = at + step, step * 0.66, gain - 3.5
    lay(x, even(die(high(clip(249319, (0.15, 2.4, 4.3, 6.4)[n], (0.15, 2.4, 4.3, 6.4)[n] + 0.9), 1500), 0.8, 0.25)), 0.1, -13)
    return within(snap(x, 2), "ruin", -19, 0.7)


@sound("body_fall", 3, -23, pitch=0.06, reach=26, most=4, gap=0.05)
def body_fall(n):
    r, x = dice(2100 + n), blank(1.0)
    first = (346694, 346693, 187136)[n]
    lay(x, even(low(event(first, 0, 0.45, (0.95, 0.9, 0.8)[n]), 2600)), 0, 0)
    lay(x, even(die(low(onset(clip(("BDrumNew_hit_v5_rr1_Sum", "bdrum_muted_ff_rr1", "BDrumNew_hit_v3_rr1_Sum")[n])), 900), 0.35, 0.09)), 0, -2)
    at = r.uniform(0.14, 0.2)  # shoulders after hips
    lay(x, even(die(low(clip((13868, 13902, 13888)[n], speed=0.8), 1200), 0.3, 0.08)), at, -5)
    lay(x, even(die(high(event(340552, 0, 0.4, 0.85), 1500), 0.4, 0.12)), at - 0.03, -15)
    rub = band(noise(0.5, 2110 + n, -3), 400, 3500) * curve([(0, 0), (0.05, 1), (0.2, 0.35), (0.5, 0)]) * wander(0.5, 18, 2120 + n, 0.2, 1)
    lay(x, even(rub), 0.02, -13)
    return within(drive(snap(x, 2), 4), "ruin", -24, 0.5)


@sound("ash", 2, -26, pitch=0.06, reach=20, most=3, gap=0.08)
def ash(n):
    long = 1.25
    sink = glide(noise(long, 2200 + n, -3), curve([(0, 2600), (0.3, 1700), (long, 420)]), 0.7)
    sink *= curve([(0, 0), (0.05, 1), (0.35, 0.75), (0.9, 0.25), (long, 0)]) * wander(long, 26, 2210 + n, 0.45, 1)
    sand = clip(245681, 0.4 + n, 0.4 + n + long, speed=1.0, a=0.05, b=0.5)[: n_of(long)]
    tick = lambda r: die(high(noise(0.012, int(r.integers(1 << 30))), r.uniform(1800, 5000)), 0.012, r.uniform(0.0006, 0.003)) * r.uniform(0.1, 1) ** 2
    embers = grains(long, 150, 2220 + n, tick, curve([(0, 0.4), (0.2, 1), (long, 0.05)]))
    breath = glide(noise(long, 2230 + n, -5), curve([(0, 420), (0.25, 300), (long, 130)]), 1.6) * curve([(0, 0), (0.12, 1), (long, 0)])
    glow = sum(tone(curve([(0, f), (long, f * 0.94)])) for f in (587, 880, 1319)) * curve([(0, 0), (0.15, 1), (long, 0)])
    x = mix((sink, 0, 0), (high(sand, 600), 0, -8), (embers, 0, -4), (breath, 0, -3), (thump(110, 0.2, 0.05), 0, -9), (glow, 0, -24))
    return within(x, "ruin", -20, 0.8)


# --- bows ----------------------------------------------------------------------------


group("Bows")


@sound("bow_draw", 2, -31, pitch=0.05, reach=16, most=2, gap=0.08, soft=True)
def bow_draw(n):
    """Wood and sinew under growing tension."""
    long = (0.5, 0.44)[n]
    e = curve([(0, 0), (0.05, 0.6), (long * 0.8, 1), (long, 0)])
    creak = high(clip(("127555", "13840")[n], (0.4, 0.05)[n], None, (0.8, 0.7)[n]), 250)
    creak = np.pad(creak, (0, max(0, len(e) - len(creak))))[: len(e)] * e
    grain = grains(long, 60, 2300 + n, lambda r: die(band(noise(0.02, int(r.integers(1 << 30))), 500, 2600), 0.02, 0.003) * r.uniform(0.2, 1), curve([(0, 0.2), (long, 1)])) * e
    limb = glide(noise(long, 2310 + n, -4), curve([(0, 190), (long, 330)]), 6.0) * e
    x = mix((creak, 0, 0), (grain, 0, -6), (limb, 0, -6))
    return within(x, "ruin", -24, 0.3)


@sound("bow_shot", 4, -24, pitch=0.06, reach=26, most=4, gap=0.03)
def bow_shot(n):
    r = dice(2400 + n)
    loose = high(event(("394178", "394185", "394180", "394178")[n], 0, 0.3, (1.0, 1.0, 0.95, 0.86)[n]), 120)
    limb = die(onset(clip(("HDrumS_HitMuted_v3_rr1_Sum", "HDrumS_HitMuted_v3_rr2_Sum", "HDrumS_HitMuted_v2_rr1_Sum", "HDrumS_HitMuted_v2_rr2_Sum")[n], speed=r.uniform(0.95, 1.1))), 0.16, 0.035)
    knock = die(high(clip(KNOCKS[n], speed=r.uniform(0.7, 0.85)), 200), 0.12, 0.02)
    string = die(high(onset(clip(("BKCtbss_Pizz_C1_v3_rr1", "BKCtbss_Pizz_E1_v3_rr1", "BKCtbss_Pizz_C1_v3_rr2", "BKCtbss_Pizz_E1_v3_rr2")[n], speed=r.uniform(1.5, 1.8))), 150), 0.22, 0.045)
    flight = air(0.26, 1300, 2300, 900, 2410 + n, q=1.8, peak=0.12) * fall(0.26, 0.09)
    x = mix((loose, 0, 0), (limb, 0, -2), (knock, 0, -5), (string, 0.001, -4), (flight, 0.012, -8))
    return within(drive(snap(x, 3), 4), "ruin", -22, 0.4)


@sound("arrow_hit", 4, -21, pitch=0.07, reach=26, most=5, gap=0.02)
def arrow_hit(n):
    r = dice(2500 + n)
    drum = ("HDrumS_HitMuted_v3_rr2_Sum", "HDrumL_HitMuted_v2_rr1_Sum", "HDrumS_HitMuted_v3_rr1_Sum", "HDrumL_HitMuted_v2_rr2_Sum")[n]
    body = die(onset(clip(drum, speed=(0.85, 1.5, 0.92, 1.4)[n])), 0.14, 0.035)
    thock = die(high(clip(("386226", "13871", "13873", "386226")[n], speed=(1.25, 1.2, 1.1, 1.4)[n]), 220), 0.13, 0.025)
    bone = die(high(event(CRACKS[3 - n], 0, 0.2, 1.3), 1300), 0.13, 0.03)
    stick = die(high(clip(KNOCKS[n + 1], speed=r.uniform(1.5, 1.9)), 500), 0.12, 0.02)  # the shaft shakes
    x = mix((body, 0, 0), (thock, 0, -1), (bone, 0.001, -4), (stick, 0.004, -7), (stick * 0.6, 0.032, -12))
    return within(drive(snap(x, 3, -1), 5), "ruin", -22, 0.35)


@sound("arrow_stone", 3, -25, pitch=0.07, reach=24, most=4, gap=0.03)
def arrow_stone(n):
    r, x = dice(2600 + n), blank(0.6)
    tick = die(high(event("389692", n, 0.12, r.uniform(1.0, 1.25)), 900), 0.12, 0.02)
    steel = die(high(clip(SWORDS[n + 2], speed=r.uniform(1.5, 1.8)), 3500), 0.22, 0.035)
    lay(x, even(tick), 0, 0)
    lay(x, even(steel), 0, -7)
    lay(x, even(die(clip(KNOCKS[n], speed=1.6), 0.1, 0.02)), 0, -4)
    at, step, gain = r.uniform(0.07, 0.1), r.uniform(0.07, 0.1), -5.0
    while step > 0.022:  # the shaft clatters away over the flagstones
        lay(x, even(die(high(clip(KNOCKS[int(r.integers(0, 6))], speed=r.uniform(1.5, 2.3)), 600), 0.08, 0.014)), at, gain + r.uniform(-3, 1))
        at, step, gain = at + step * r.uniform(0.8, 1.2), step * 0.76, gain - 2.2
    return within(drive(x, 3), "ruin", -18, 0.5)


@sound("arrow_rain", 1, -20, pitch=0.04, reach=36, most=2, gap=0.3)
def arrow_rain(n):
    r, x = dice(2700), blank(1.6)
    bows = [low(event("394181", 0, 0.3, r.uniform(0.9, 1.4)), 7000) for _ in range(3)]
    for k in range(34):
        at = 0.02 + 1.15 * r.beta(1.15, 1.35)
        lay(x, even(bows[k % 3]), max(0, at - 0.12), r.uniform(-20, -13))
        hit = (arrow_hit if r.uniform() < 0.45 else arrow_stone)(int(r.integers(0, 3)))
        lay(x, even(tape(hit, r.uniform(0.85, 1.25))), at, r.uniform(-13, -2))
    lay(x, even(air(1.3, 500, 1500, 420, 2710, q=0.8, peak=0.4)), 0, -9)
    return within(drive(x, 4), "ruin", -19, 0.7)
