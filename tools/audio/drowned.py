"""The drowned: guards, singers and wardens of the fortress in the sea. Water, iron and voices."""
from dsp import *
from listing import group, sound
from magic import rubble, rush
from souls import bronze, shape, throat
from things import clank
from voices import choir, ghost, singer

JUMP = "195877"  # somebody jumps from a pier into a harbour basin

group("The drowned")


@sound("thrall_wake", 3, -26, pitch=0.06, reach=26, most=2, gap=0.25, soft=True)
def thrall_wake(n):
    """A guard who drowned long ago gets up: a breath through water, and the water that runs out of the iron."""
    r, long = dice(8000 + n), (1.0, 0.85, 1.15)[n]
    e = [(0, 0), (0.08, 0.7), (0.3, 1), (long * 0.7, 0.55), (long, 0)]
    breath = shape(high(tape(clip("238494", 0.28, 1.4), (0.62, 0.7, 0.55)[n]), 90), e)
    gargle = shape(band(tape(clip("190580"), (0.5, 0.58, 0.44)[n]), 70, 2800), e)
    bubbles = shape(band(tape(clip("423959", (0.5, 2.4, 4.6)[n], None), 0.42), 90, 2400), e)
    pour = shape(band(clip("162888", (1.0, 3.4, 5.8)[n], None, 0.72), 350, 6500), [(0, 0), (0.2, 1), (long * 0.8, 0.6), (long + 0.25, 0)])
    x = mix((throat(breath, 26, 8010 + n, 0.55, 5), 0, 0), (gargle, 0, -4), (bubbles, 0.04, -1), (pour, 0, -4))
    for at in (0.02, long * 0.45, long * 0.8):  # his armour
        lay(x, even(low(clank(r, 0.08), 3200)), at + r.uniform(0, 0.05), r.uniform(-7, -3))
    return within(drive(x, 3), "crypt", -13, 0.9)


@sound("choir_wake", 3, -25, pitch=0.04, reach=28, most=2, gap=0.25, soft=True)
def choir_wake(n):
    """Singers slide into a narrow cluster and break off, as if they had noticed somebody."""
    r, long, x = dice(8100 + n), (0.8, 0.7, 0.9)[n], blank(1.0)
    stop = curve([(0, 0), (0.1, 0.45), (long * 0.7, 1), (long - 0.05, 0.95), (long, 0)], n_of(1.0))
    for k, (start, goal) in enumerate((((66, 69), (72, 70), (76, 72)), ((71, 67), (65, 68), (74, 71)), ((68, 71), (76, 72), (79, 74)))[n]):
        way = curve([(0, start), (0.1, start), (long * 0.65, goal), (1.0, goal)], smooth=True)
        lay(x, singer(way, 1.0, r, "f", ("straight", "pp"), "ou") * stop, 0.0, -1.5 * k)
    breath = shape(high(ghost(66, 0.8, 8110 + n), 500), [(0, 0), (0.3, 1), (long, 0)])
    return within(mix((x, 0, 0), (breath, 0, -12)), "nave", -9, 1.1)


@sound("choir_ward", 2, -23, pitch=0.03, reach=30, most=2, gap=0.15, soft=True)
def choir_ward(n):
    """A warm open fifth closes round those who stand near."""
    root, x = (50, 48)[n], blank(1.45, True)
    for k, (up, sex, gain) in enumerate(((12, "mf", 0), (19, "mf", -1), (0, "m", -2), (24, "f", -7))):
        lay(x, even(choir(root + up, 1.4, 8200 + 10 * n + k, 4, sex, ("pp", "forte"), "oa", attack=0.3, release=0.9)), 0, gain)
    chime = low(clip(("sus_D4_r01_main", "sus_C4_r01_main")[n]), 2500)[: n_of(1.4)] * curve([(0, 0.3), (0.3, 1), (1.4, 0)])
    air = rush(1.3, [(0, 500), (0.3, 1100), (1.3, 500)], [(0, 0), (0.3, 1), (1.3, 0)], 8230 + n, 1.0)
    return within(mix((x.mean(1), 0, 0), (chime, 0, -12), (air, 0, -14)), "nave", -11, 1.3)


@sound("wail", 2, -18, pitch=0.03, reach=60, most=2, gap=0.3)
def wail(n):
    """The matron's cry: a cluster that climbs and thins out while it runs through the hall."""
    r, long = dice(8300 + n), 2.0
    e = curve([(0, 0), (0.03, 0.75), (0.28, 1), (0.65, 0.75), (1.3, 0.3), (long, 0)])
    x = blank(long + 0.2)
    for k, gain in enumerate((-4, -5, 0, -5, -6)):  # one leads, nobody sings what her neighbour sings
        foot = (62, 60)[n] + (0, 1.3, 7, 8.2, 11.4)[k]
        way = curve([(0, foot - 4), (0.14, foot), (0.6, foot + 3), (long, foot + 8 + 0.8 * k)], smooth=True)
        lay(x, singer(way, long, r, "f", ("forte", "straight"), "ao") * e, 0.012 * k, gain)
    breath = sum(shape(high(tape(ghost(m, 2.6, 8310 + m + n), curve([(0, 0.9), (0.4, 1.05), (long, 1.5)])), 300), [(0, 0), (0.05, 0.8), (0.35, 1), (long, 0)]) for m in (62, 67, 73))
    air = rush(long, [(0, 600), (0.35, 1900), (long, 4500)], [(0, 0), (0.03, 0.8), (0.3, 1), (long, 0)], 8330 + n, 1.1, -2)
    push = die(onset(clip(("EthnicLargeMallet_hit_ff_1", "EthnicLargeMallet_hit_ff_2")[n], speed=0.6)), 0.6, 0.13)
    x = mix((throat(x, 19, 8340 + n, 0.15, 3), 0, 0), (breath, 0, -8), (air, 0, -11), (push, 0, -6))
    return within(drive(x, 3), "nave", -11, 1.6)[: n_of(2.8)]


@sound("toll", 2, -14, pitch=0.02, reach=60, most=3, gap=0.3)
def toll(n):
    """The warden's hammer is a bell, and it strikes the ground. The next stroke comes after 0.95 s: the body is short."""
    voice = die(bronze((98.0, 92.5)[n], 2.6, 8400 + n, 0.5, 1.0), 2.6, 0.42, 0.05)
    tube = die(onset(clip(("chimes_C3_f_rr1", "chimes_D3_ff_rr1")[n], speed=0.42)), 1.6, 0.3)
    iron = die(onset(clip(("metal_hit5", "metal_hit7")[n], speed=0.55)), 0.5, 0.1)
    drum = die(high(onset(clip(("bdrum_fff_rr1", "bdrum_fff_rr2")[n], speed=0.62)), 45), 1.0, 0.2)
    deep = thump((46, 43)[n], 0.7, 0.15, 2.5, 0.04, 2.0)
    slab = die(high(event("369981", (0, 3)[n], 0.5, 0.65), 60), 0.4, 0.09)
    stones = rubble(0.8, 22, 8410 + n, curve([(0, 1), (0.8, 0)]), 1.3)
    x = mix((voice, 0, 0), (tube, 0, -5), (iron, 0, -2), (drum, 0, 0), (deep, 0.003, -7), (slab, 0, -3), (low(stones, 3500), 0.06, -12))
    return within(drive(snap(x, 2), 5), "nave", -17, 1.5)[: n_of(2.6)]


@sound("drown", 3, -18, pitch=0.05, reach=34, most=3, gap=0.06)
def drown(n):
    """A fountain of black water breaks through the floor and falls back."""
    push = die(onset(clip(("bdrum_muted_fff_rr1", "bdrum_muted_ff_rr1", "bdrum_muted_fff_rr2")[n], speed=(0.85, 0.95, 0.78)[n])), 0.45, 0.1)
    deep = thump((58, 63, 54)[n], 0.4, 0.09, 2.2, 0.03, 1.8)
    slab = die(high(event("369981", (1, 4, 2)[n], 0.3, 0.85), 90), 0.25, 0.05)
    burst = die(high(event(JUMP, 0, 0.9, (0.8, 0.95, 0.7)[n]), 120), 0.8, 0.2, 0.05)
    rock = die(event(("404829", "378262", "404829")[n], 0, 0.6, (0.8, 0.85, 0.66)[n]), 0.6, 0.15)
    jet = rush(0.6, [(0, 700), (0.05, 2600), (0.35, 1500), (0.6, 800)], [(0, 0.5), (0.02, 1), (0.2, 0.55), (0.6, 0)], 8500 + n, 1.0, -2)
    back = shape(high(clip("316744", 0.02, None, (0.9, 1.0, 0.8)[n]), 180), [(0, 0), (0.16, 1), (0.3, 0.6), (0.55, 0)])  # it comes down again
    drops = grains(0.5, 40, 8510 + n, lambda r: die(high(event("249930", int(r.integers(0, 6)), 0.15, r.uniform(0.7, 1.4)), 400), 0.12, 0.03) * r.uniform(0.2, 1), curve([(0, 0.3), (0.2, 1), (0.5, 0)]))
    x = mix((push, 0, -1), (deep, 0.002, -8), (slab, 0, -5), (burst, 0, 0), (rock, 0, -2), (jet, 0, -6), (back, 0.38, -4), (drops, 0.42, -11))
    return within(drive(snap(x, 2), 4), "crypt", -17, 0.8)
