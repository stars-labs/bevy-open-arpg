"""Feet, leather and everything that moves fast."""
from dsp import *
from hits import air
from listing import group, sound
from magic import rubble, rush, sparks
from souls import shape


def cloth_rub(seconds, seed, top=3200, speed=1.0):
    """Heavy cloth and leather against each other."""
    r = dice(seed)
    name, long = (("97167", 8.0), ("396429", 1.0), ("14186", 0.8))[int(r.integers(0, 3))]
    x = band(clip(name, r.uniform(0, long * 0.4), None, speed), 180, top)[: n_of(seconds)]
    x = compress(x / (np.abs(x).max() + 1e-9), -26, 4, 0.002, 0.08)  # no single flap stands out
    return np.pad(x, (0, n_of(seconds) - len(x)))


group("Moves")


@sound("dash", 2, -25, pitch=0.05, reach=24, most=3, gap=0.06)
def dash(n):
    long = (0.36, 0.40)[n]
    push = die(low(event("173596", n, 0.2, 0.75), 2600), 0.16, 0.035)
    boot = die(onset(clip(("Cajon_hit1_f_rr1", "Cajon_hit1_f_rr2")[n], speed=0.8)), 0.16, 0.04)
    wide = air(long, 230, (880, 760)[n], 260, 6400 + n, q=0.9, peak=0.3, slope=-4)
    edge = air(long, 700, 2300, 800, 6410 + n, q=1.6, peak=0.28)
    mail = die(high(event(("340534", "340552")[n], 0, 0.3, 0.9), 2500), 0.3, 0.09)
    cape = shape(cloth_rub(long, 6420 + n), [(0, 0), (0.04, 1), (long, 0)])
    x = mix((push, 0, -3), (boot, 0, -3), (wide, 0.0, 0), (edge, 0.01, -8), (cape, 0.02, -6), (mail, 0.05, -15))
    return within(drive(x, 3), "ruin", -21, 0.4)


@sound("evade", 3, -27, pitch=0.06, reach=22, most=2, gap=0.08)
def evade(n):
    r, long = dice(6500 + n), (0.42, 0.46, 0.39)[n]
    foot = die(low(event("173596", 2 + n, 0.2, 0.85), 3000), 0.14, 0.03)
    puff = air(long, 300, (1150, 980, 1300)[n], 340, 6510 + n, q=1.0, peak=0.36, slope=-4)
    flap = shape(cloth_rub(long, 6520 + n, 4200, r.uniform(0.9, 1.1)), [(0, 0), (0.05, 1), (0.16, 0.4), (0.26, 0.8), (long, 0)])
    knee = die(low(event("411743", n, 0.2, 0.7), 1500), 0.18, 0.05)  # comes down on one knee
    x = mix((foot, 0, -4), (puff, 0, 0), (flap, 0.01, -1), (knee, long * 0.62, -5))
    return within(drive(x, 2), "ruin", -22, 0.4)


@sound("blink", 2, -24, pitch=0.05, reach=26, most=3, gap=0.06)
def blink(n):
    """The air closes behind somebody who is no longer there."""
    suck = rush(0.13, [(0, 350), (0.13, (2600, 2200)[n])], [(0, 0.05), (0.11, 1), (0.13, 0)], 6600 + n, 1.2)
    clap = die(onset(clip(("EthnicLargeHand_hit_f_1", "EthnicLargeHand_hit_f_4")[n], speed=0.9)), 0.3, 0.07)
    pop = die(onset(clip("386380", speed=(0.9, 0.78)[n])), 0.3, 0.05)
    trail = rush(0.5, [(0, 1500), (0.1, 900), (0.5, 280)], [(0, 1), (0.12, 0.4), (0.5, 0)], 6610 + n, 1.0)
    dust = high(sparks(0.6, 70, 6620 + n), 2500)
    x = mix((suck, 0, -8), (clap, 0.125, 0), (pop, 0.125, -4), (trail, 0.125, -5), (dust, 0.15, -14))
    return within(drive(x, 4), "crypt", -17, 0.8)


@sound("land", 2, -21, pitch=0.05, reach=30, most=3, gap=0.06)
def land(n):
    boots = die(low(event("187136", 0, 0.4, (0.8, 0.7)[n]), 2600), 0.3, 0.07)
    drum = die(onset(clip(("bdrum_muted_ff_rr1", "BDrumNew_hit_v5_rr2_Sum")[n], speed=0.95)), 0.35, 0.085)
    slab = die(high(event("369981", 2 + n, 0.3, 1.0), 120), 0.26, 0.05)
    mail = die(high(event("340552", n, 0.4, 0.9), 1500), 0.35, 0.09)
    grit = rubble(0.35, 30, 6700 + n, curve([(0, 1), (0.35, 0)]), 0.5)
    second = die(low(event("187136", 0, 0.3, 1.0), 1800), 0.2, 0.05)
    x = mix((boots, 0, 0), (drum, 0, -1), (slab, 0, -4), (mail, 0.02, -13), (grit, 0.03, -15), (second, (0.055, 0.075)[n], -5))
    return within(drive(snap(x, 2), 4), "ruin", -19, 0.6)


# --- steps ---------------------------------------------------------------------------


@sound("step_stone", 6, -33, pitch=0.07, reach=16, most=6, gap=0.04)
def step_stone(n):
    """A boot with nails on wet flagstones: the heel, then the sole."""
    r = dice(6800 + n)
    heel = die(high(event("235470", 2 + 3 * n, 0.16, r.uniform(0.86, 0.98)), 90), 0.13, 0.03)
    sole = die(high(event("173596", n, 0.2, r.uniform(0.9, 1.05)), 300), 0.16, 0.04)
    weight = die(low(onset(clip("Cajon_hit1_f_rr1" if n % 2 else "Cajon_hit1_f_rr2", speed=r.uniform(0.75, 0.9))), 500), 0.12, 0.03)
    nail = die(high(event("389692", n % 5, 0.05, r.uniform(1.1, 1.5)), 2500), 0.04, 0.008)
    wet = band(noise(0.09, 6810 + n), 1800, 7000) * curve([(0, 0), (0.01, 1), (0.09, 0)])
    x = mix((heel, 0, 0), (weight, 0, -3), (sole, r.uniform(0.035, 0.06), -4), (nail, 0.001, -11), (wet, 0.04, -14))
    return within(low(x, 9000, 1), "ruin", -20, 0.35)


@sound("step_dirt", 6, -34, pitch=0.07, reach=16, most=6, gap=0.04)
def step_dirt(n):
    r = dice(6900 + n)
    crunch = die(high(event("353799", n, 0.26, r.uniform(0.85, 0.98)), 120), 0.24, 0.07)
    roll = die(high(event(("398778", "401346")[n % 2], 1 + n, 0.2, r.uniform(0.9, 1.05)), 400), 0.18, 0.05)
    weight = die(low(onset(clip("HDrumL_HitMuted_v2_rr1_Sum" if n % 2 else "HDrumL_HitMuted_v2_rr2_Sum", speed=r.uniform(0.9, 1.1))), 400), 0.12, 0.03)
    x = mix((crunch, 0, 0), (weight, 0, -4), (roll, r.uniform(0.03, 0.06), -6))
    return within(low(x, 7500, 1), "ruin", -26, 0.25)


@sound("step_water", 4, -32, pitch=0.07, reach=18, most=6, gap=0.04)
def step_water(n):
    r = dice(7000 + n)
    slosh = die(high(event("249911", 1 + n, 0.4, r.uniform(0.85, 1.0)), 150), 0.34, 0.09)
    drip = die(high(event("249930", n, 0.3, r.uniform(0.95, 1.1)), 500), 0.28, 0.08)
    weight = die(low(onset(clip("Cajon_hit1_f_rr1", speed=r.uniform(0.7, 0.85))), 450), 0.13, 0.035)
    x = mix((slosh, 0, 0), (weight, 0, -5), (drip, r.uniform(0.04, 0.09), -6))
    return within(low(x, 9500, 1), "ruin", -21, 0.4)


@sound("cloth", 3, -36, pitch=0.08, reach=12, most=3, gap=0.08, soft=True)
def cloth(n):
    long = (0.3, 0.36, 0.33)[n]
    rub = shape(cloth_rub(long, 7100 + n, 5000), [(0, 0), (0.05, 1), (long * 0.5, 0.35), (long, 0)])
    sweep = air(long, 300, 900, 330, 7110 + n, q=0.8, peak=0.3, slope=-4)
    return mix((rub, 0, 0), (sweep, 0, -7))
