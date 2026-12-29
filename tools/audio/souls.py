"""The powers of the soul binder, and the voices of everything that is not human any more."""
from dsp import *
from listing import group, sound
from magic import rubble, rush
from voices import choir, ghost

LION, BEAR = "223978", "yell-YELLGrizzlyBearVocalizations20160520Android1.mp3"
BULL, SNAKE = "202072", "160350"


def shape(x, points):
    """Fits a sound into a curve; what is missing is silence."""
    e = curve(points)
    x = np.pad(x, (0, max(0, len(e) - len(x))))[: len(e)]
    return x * e


def throat(x, rate, seed, depth=0.6, amount=9.0):
    """Roughness: the beat of vocal folds that are too big, and the distortion of a mouth that is not made for it."""
    t = np.arange(len(x)) / SR
    jitter = np.cumsum(1 + 0.25 * low(noise(len(x) / SR + 0.01, seed), 9)[: len(x)]) / SR
    beat = 0.5 + 0.5 * np.sin(2 * np.pi * rate * (0.5 * t + 0.5 * jitter))
    return drive(x * (1 - depth + depth * beat**0.7), amount)


group("Soul")


@sound("soul_cast", 3, -23, pitch=0.06, reach=26, most=4, gap=0.05)
def soul_cast(n):
    note = (57, 55, 60)[n]
    breath = rush(0.6, [(0, 1100), (0.06, 2700), (0.6, 800)], [(0, 0), (0.008, 0.6), (0.05, 1), (0.22, 0.3), (0.6, 0)], 5100 + n, 1.3, -2)
    a = shape(high(ghost(note, 0.7, 5110 + n), 160), [(0, 0), (0.02, 1), (0.2, 0.6), (0.62, 0)])
    b = shape(high(ghost(note + 7, 0.7, 5120 + n), 250), [(0, 0), (0.05, 1), (0.25, 0.5), (0.6, 0)])
    low_ = tone(curve([(0, 128), (0.1, 98), (0.5, 73)])) * curve([(0, 0), (0.006, 1), (0.12, 0.6), (0.5, 0)])
    puff = die(onset(clip(("EthnicLargeHand_hit_mp_1", "EthnicLargeHand_hit_mp_4", "EthnicLargeHand_hit_mp_2")[n], speed=0.9)), 0.2, 0.05)
    motes = band(noise(0.6, 5130 + n), 5500, 9500) * curve([(0, 0), (0.05, 1), (0.6, 0)]) * wander(0.6, 40, 5140 + n)
    x = mix((breath, 0, -1), (a, 0, 0), (b, 0.015, -5), (low_, 0, -4), (puff, 0, -4), (motes, 0.02, -15))
    return within(drive(x, 3), "crypt", -15, 0.8)


@sound("soul_hit", 3, -21, pitch=0.07, reach=26, most=4, gap=0.04)
def soul_hit(n):
    note = (50, 53, 48)[n]
    drum = die(onset(clip(("EthnicLargeHand_hit_f_1", "EthnicLargeHand_hit_f_4", "EthnicLargeHand_hit_mp_1")[n], speed=0.9)), 0.24, 0.06)
    gasp = shape(high(tape(clip(f"ork-ugh_rr{n + 1}", 0.06), 0.85), 200), [(0, 0), (0.004, 1), (0.1, 0.45), (0.3, 0)])
    cold = ring([(hz(note + 12) * k, tau, g) for k, tau, g in ((1, 0.17, 0), (1.5, 0.14, -2), (2.41, 0.1, -4), (3.82, 0.08, -7), (6.1, 0.05, -10))], 0.6, n)
    torn = rush(0.2, [(0, 500), (0.2, 3200)], [(0, 0), (0.17, 1), (0.2, 0)], 5210 + n, 1.4)  # something is pulled out
    wail = shape(high(ghost(note + 12, 0.5, 5220 + n, start=0.2), 250), [(0, 0), (0.03, 1), (0.4, 0)])
    x = mix((drum, 0, 0), (gasp, 0, -3), (cold, 0, -5), (low(torn, 6000), 0.05, -12), (wail, 0.05, -6))
    return within(drive(snap(x, 3), 4), "crypt", -16, 0.7)


@sound("seal", 1, -17, pitch=0.02, reach=40, most=1, gap=0.3)
def seal(n):
    x = blank(3.0)
    for k, at in enumerate((0.0, 0.15, 0.30, 0.45)):  # four pillars rise and lock
        lay(x, even(die(onset(clip(("bdrum_muted_ff_rr1", "bdrum_muted_fff_rr1", "bdrum_muted_ff_rr1", "bdrum_muted_fff_rr2")[k], speed=0.8 + 0.05 * k)), 0.5, 0.12)), at, -5 + k)
        lay(x, even(die(high(event("369981", k, 0.4, 0.8 + 0.06 * k), 90), 0.35, 0.09)), at, -6 + k)
        lay(x, even(rush(0.15, [(0, 260), (0.15, 900)], [(0, 0), (0.12, 1), (0.15, 0)], 5300 + k, 1.2)), max(0, at - 0.13), -11)
    lay(x, even(rubble(0.9, 22, 5310)), 0.1, -13)
    chord = sum(choir(m, 2.3, 5320 + m, 5, sex, ("forte", "straight"), "ao", attack=0.12, release=1.3) for m, sex in ((50, "m"), (57, "m"), (62, "m"), (65, "mf"), (69, "f")))
    lay(x, even(chord.mean(1)), 0.42, 0)
    lay(x, even(die(onset(clip("gong_mf", speed=0.7)), 2.2, 0.7)), 0.45, -9)
    return within(drive(x, 3), "nave", -13, 1.6)[: n_of(3.0)]


@sound("spirit", 2, -25, pitch=0.08, reach=24, most=3, gap=0.1)
def spirit(n):
    note, long = (62, 58)[n], 1.0
    bend = curve([(0, 0.88), (0.3, 1.0), (0.55, 1.06), (long, 0.8)])
    x = blank(1.2)
    for k, (up, gain) in enumerate(((0, 0), (0.12, -3), (-12, -4), (7, -8))):
        v = tape(ghost(note + up, 1.6, 5400 + 10 * n + k, "mf" if up < 0 else "f"), bend * (1 + 0.004 * k))
        lay(x, even(shape(high(v, 180), [(0, 0), (0.12, 1), (0.5, 0.7), (long, 0)])), 0.02 * k, gain)
    air = rush(long, [(0, 700), (0.35, 2300), (long, 900)], [(0, 0), (0.2, 1), (long, 0)], 5450 + n, 1.6, -2)
    lay(x, even(air), 0, -9)
    return within(x, "nave", -11, 1.2)


@sound("exchange", 1, -22, pitch=0.04, reach=26, most=2, gap=0.1)
def exchange(n):
    """Two bodies pass through each other: one rush falls, one rises, and they meet."""
    long, meet = 0.7, 0.2
    out_ = rush(long, [(0, 2400), (meet, 900), (long, 240)], [(0, 0), (0.02, 0.6), (meet, 1), (long, 0)], 5500, 1.5)
    in_ = rush(long, [(0, 240), (meet, 800), (long, 2900)], [(0, 0), (0.05, 0.4), (meet, 1), (0.4, 0.4), (long, 0)], 5501, 1.5)
    a = shape(high(tape(ghost(55, 1.2, 5510), curve([(0, 1.3), (long, 0.7)])), 160), [(0, 0), (0.03, 0.8), (meet, 1), (long, 0)])
    b = shape(high(tape(ghost(62, 1.2, 5511), curve([(0, 0.7), (long, 1.3)])), 250), [(0, 0), (0.08, 0.5), (meet, 1), (long, 0)])
    clap = die(onset(clip("EthnicLargeMallet_hit_f_1", speed=0.8)), 0.4, 0.09)
    x = mix((out_, 0, 0), (in_, 0, -1), (a, 0, -2), (b, 0, -4), (clap, meet, -1))
    return within(drive(x, 3), "crypt", -14, 0.9)


@sound("bolt", 3, -20, pitch=0.06, reach=30, most=5, gap=0.03)
def bolt(n):
    """Lightning jumps to the next body: the air is torn, very dry and very short."""
    arc = die(high(event("396240", n, 0.2, (1.0, 0.85, 1.15)[n]), 500), 0.17, 0.035, 0.015)
    tear = die(high(event(("174941", "234235", "174941")[n], 0, 0.14, (1.0, 1.1, 0.85)[n]), 700), 0.12, 0.025)
    whip = die(onset(clip(("slapstick_rr2", "slapstick_rr1", "slapstick_rr2")[n], speed=(1.0, 1.1, 0.88)[n])), 0.12, 0.025)
    fizz = grains(0.18, 260, 5560 + n, lambda r: die(high(noise(0.006, int(r.integers(1 << 30))), 2500), 0.006, 0.001) * r.uniform(0.1, 1) ** 2, curve([(0, 1), (0.18, 0.05)]))
    knock = die(onset(clip(("HDrumS_HitMuted_v3_rr1_Sum", "HDrumS_HitMuted_v3_rr2_Sum", "HDrumS_HitMuted_v2_rr1_Sum")[n], speed=(0.8, 0.86, 0.75)[n])), 0.12, 0.03)
    x = mix((arc, 0, 0), (tear, 0, -1), (whip, 0, -3), (fizz, 0.004, -7), (knock, 0, -3))
    return within(drive(snap(x, 3), 5), "ruin", -25, 0.2)


def bronze(f, seconds, seed, tight=1.0, cracked=0.0):
    """A big bell by its partials: hum, prime, minor third, fifth, octave and what lies above. A crack makes them beat and rattle."""
    parts = ((0.5, 3.4, -3), (1.0, 2.4, -4), (1.19, 2.0, 0), (1.5, 1.1, -8), (2.0, 1.5, -1), (2.52, 0.8, -7), (3.01, 0.7, -5), (4.12, 0.45, -7), (5.4, 0.3, -9), (6.8, 0.2, -11), (8.3, 0.14, -13))
    x = ring([(f * k, tau * tight, g) for k, tau, g in parts], seconds, seed, beat=0.003 + 0.016 * cracked)
    if cracked:
        rattle = high(drive(x, 24), 1400) * fall(seconds, 0.35 * tight)
        x = x / np.abs(x).max() + cracked * 0.35 * rattle / np.abs(rattle).max()
    return x


group("Ground")


@sound("bell", 2, -15, pitch=0.02, reach=60, most=2, gap=0.15)
def bell_(n):
    """A cracked death bell, struck close by."""
    voice = bronze((146.8, 138.6)[n] / 1.0, 2.6, 5600 + n, 0.75, 1.0)
    tube = die(onset(clip(("chimes_D3_ff_rr1", "chimes_C3_f_rr1")[n], speed=0.5)), 2.4, 0.8)
    clapper = die(onset(clip(("metal_hit5", "metal_hit7")[n], speed=0.7)), 0.5, 0.09)
    drum = die(onset(clip(("BDrumNew_hit_v7_rr1_Sum", "BDrumNew_hit_v7_rr2_Sum")[n], speed=0.8)), 0.6, 0.13)
    wall = die(onset(clip("EthnicLargeMallet_hit_ff_1", speed=0.7)), 0.4, 0.09)
    x = mix((voice, 0, 0), (tube, 0, -4), (clapper, 0, -1), (drum, 0, 0), (wall, 0, -2))
    return within(drive(snap(x, 2), 4), "nave", -15, 1.6)[: n_of(2.8)]


# --- foes --------------------------------------------------------------------------------


@sound("roar", 3, -15, pitch=0.05, reach=60, most=2, gap=0.3, soft=True)
def roar(n):
    long = (1.9, 1.6, 2.1)[n]
    e = [(0, 0), (0.05, 0.5), (0.28, 1), (long * 0.5, 0.6), (long * 0.75, 0.35), (long, 0)]
    bend = lambda a, b, c: curve([(0, a), (0.3, b), (long, c)])
    bear = tape(clip(BEAR, (1.0, 1.5, 0.95)[n], 3.6), bend(0.5, 0.62, 0.42) * (1.0, 1.1, 0.88)[n])
    lion = tape(clip(LION, (4.2, 9.6, 14.0)[n], (6.6, 12.4, 16.0)[n]), bend(0.6, 0.74, 0.5) * (1.0, 1.08, 0.9)[n])
    ork = tape(clip(f"ork-{('argh', 'a_from_car', 'ow_from_cow')[n]}_rr{(3, 1, 2)[n]}"), bend(0.42, 0.55, 0.38))
    bull = tape(clip(BULL, 0.4), bend(0.5, 0.62, 0.45))
    deep = tape(clip("nri-AlligatorEVER1.mp3", (0.6, 8.6, 4.4)[n], None), bend(0.55, 0.6, 0.5))
    x = mix(
        (shape(high(bear, 90), e), 0, 0),
        (shape(high(lion, 90), e), 0.02, -1),
        (throat(shape(high(ork, 80), e), 31, 5600 + n), 0.0, -2),
        (shape(bull, e), 0.03, -5),
        (shape(band(deep, 45, 400), e), 0, -4),
        (shape(high(tape(clip(SNAKE, 4.9, 7.2), 0.7), 1500), e), 0.05, -11),
    )
    return within(drive(x, 6), "crypt", -13, 1.6)


group("Voices of foes")


@sound("skeleton_wake", 3, -26, pitch=0.08, reach=26, most=2, gap=0.25)
def skeleton_wake(n):
    r, long = dice(5700 + n), (0.95, 0.8, 1.05)[n]
    x = blank(long + 0.3)
    for k in range(int(r.integers(14, 19))):  # a dry jaw, faster and slower
        at = long * 0.75 * (k / 18) ** (0.8 + 0.5 * r.uniform())
        bone = clip(("422332", "422333", "422325", "422330")[int(r.integers(0, 4))], speed=r.uniform(1.3, 2.2))
        lay(x, even(die(high(bone, 300), 0.08, r.uniform(0.01, 0.022))), at, r.uniform(-9, -2))
    lay(x, even(shape(high(clip("249319", (0.15, 4.3, 6.4)[n], None, 0.9), 1800), [(0, 0), (0.05, 1), (long, 0)])), 0, -8)
    fry = throat(shape(band(tape(clip(f"ork-inhale_rr{(1, 4, 6)[n]}"), 0.75), 250, 5000), [(0, 0), (0.15, 1), (long * 0.6, 0.8), (long, 0)]), 43, 5710 + n, 0.85, 5)
    lay(x, even(fry), 0.02, -3)
    wind_ = rush(long, [(0, 900), (0.3, 1700), (long, 650)], [(0, 0), (0.12, 1), (0.5, 0.5), (long, 0)], 5720 + n, 2.2, -2)
    lay(x, even(wind_), 0, -8)
    return within(x, "ruin", -17, 0.7)


@sound("acolyte_wake", 3, -26, pitch=0.06, reach=26, most=2, gap=0.25, soft=True)
def acolyte_wake(n):
    """A burnt throat that begins a prayer and does not finish it."""
    long = (0.9, 1.05, 0.8)[n]
    word = (("ork-oo_from_too_rr1", "ork-o_from_go_rr2", "ork-u_from_luck_rr1")[n], ("ork-ee_from_beer_rr1", "ork-ow_from_cow_rr1", "ork-oy_from_boy_rr2")[n])
    e = [(0, 0), (0.06, 0.8), (0.25, 1), (long * 0.6, 0.6), (long, 0)]
    a = tape(clip(word[0])[::-1], curve([(0, 0.62), (0.3, 0.75), (long, 0.55)]))
    b = tape(clip(word[1])[::-1], curve([(0, 0.6), (0.3, 0.74), (long, 0.56)]) * 1.012)
    hiss = shape(high(tape(clip("193811", (6.0, 9.0, 12.0)[n], None)[::-1], 0.8), 900), e)
    ember = rush(long, [(0, 300), (0.2, 900), (long, 260)], e, 5800 + n, 0.9)
    x = mix((shape(band(a, 110, 3200), e), 0, 0), (shape(band(b, 110, 3200), e), 0.03, -3), (hiss, 0, -9), (ember, 0, -9))
    return within(drive(x, 4), "crypt", -12, 1.0)


@sound("stalker_wake", 3, -25, pitch=0.08, reach=26, most=2, gap=0.25)
def stalker_wake(n):
    long = (0.8, 0.7, 0.95)[n]
    e = [(0, 0), (0.03, 0.8), (0.2, 1), (long * 0.6, 0.55), (long, 0)]
    a = shape(high(tape(clip(SNAKE, (2.2, 1.0, 18.3)[n], None), (0.72, 0.8, 0.66)[n]), 400), e)
    b = shape(high(tape(clip("154636", 0.35), (0.85, 1.0, 0.75)[n]), 250), e)
    click = grains(long, 46, 5900 + n, lambda r: die(high(clip("422325", speed=r.uniform(2.2, 3.2)), 900), 0.03, 0.006) * r.uniform(0.3, 1), curve([(0, 1), (long * 0.7, 0.4), (long, 0)]))
    growl = throat(shape(band(tape(clip("389617", 0.1), 1.3), 90, 1800), e), 38, 5910 + n, 0.7, 6)
    x = mix((a, 0, 0), (b, 0.01, -2), (click, 0.05, -8), (growl, 0, -5))
    return within(drive(x, 3), "ruin", -18, 0.6)


@sound("brute_wake", 3, -21, pitch=0.05, reach=32, most=2, gap=0.3)
def brute_wake(n):
    long = (1.1, 0.95, 1.25)[n]
    e = [(0, 0), (0.03, 0.8), (0.2, 1), (long * 0.6, 0.6), (long, 0)]
    voice = throat(shape(tape(clip(f"ork-{('ugh', 'argh', 'oh')[n]}_rr{n + 1}"), curve([(0, 0.55), (0.2, 0.66), (long, 0.46)])), e), 27, 6000 + n, 0.5, 8)
    bison = shape(tape(clip("yell-YELLMM8K2005918Bison.mp3", 8.9, 9.69, b=0.12), (0.75, 0.85, 0.68)[n]), e)  # at 9.71 it knocks against the microphone
    bear = shape(tape(clip(BEAR, (1.2, 1.8, 2.3)[n], 3.6), 0.6), e)
    x = mix((high(voice, 60), 0, 0), (bison, 0.02, -3), (high(bear, 80), 0.03, -4))
    return within(drive(x, 3), "ruin", -16, 0.8)


@sound("imp_wake", 3, -26, pitch=0.09, reach=26, most=2, gap=0.25)
def imp_wake(n):
    """A small, sneering chatter."""
    r, x, at = dice(6100 + n), blank(1.1), 0.0
    top = (1.75, 1.95, 1.6)[n]
    for k in range((7, 9, 6)[n]):
        word = ("ork-ey_rr1", "ork-hey_rr2", "ork-ay_rr1", "ork-ea_from_meat_rr1", "ork-e_from_pet_rr2")[int(r.integers(0, 5))]
        piece = clip(word, 0.08, 0.36, top * r.uniform(0.86, 1.14) * (1 - 0.035 * k))
        piece = high(die(piece, r.uniform(0.05, 0.1), 0.05, 0.02), 450)
        lay(x, even(fade(piece, 0.004, 0.015)), at, r.uniform(-5, 0) - 0.6 * k)
        at += r.uniform(0.065, 0.11)
    tail = shape(high(tape(clip(SNAKE, 9.5, None), 1.35), 1800), [(0, 0), (0.04, 1), (0.3, 0)])
    lay(x, even(tail), at - 0.05, -14)
    return within(drive(x, 5), "ruin", -16, 0.6)


@sound("boss_wake", 2, -17, pitch=0.03, reach=60, most=1, gap=0.5, soft=True)
def boss_wake(n):
    """It breathes in, then it speaks to the walls."""
    x = blank(3.0)
    draw = tape(clip(f"ork-inhale_rr{(3, 7)[n]}"), 0.42)
    lay(x, even(shape(band(draw, 120, 3500), [(0, 0), (0.7, 1), (0.9, 0)])), 0, -8)
    e = [(0, 0), (0.12, 0.8), (0.5, 1), (1.1, 0.7), (1.7, 0)]
    bend = curve([(0, 0.4), (0.4, 0.5), (1.8, 0.33)])
    ork = throat(shape(high(tape(clip(("ork-ow_from_cow_rr3", "ork-a_from_car_rr2")[n]), bend), 50), e), 23, 6200 + n, 0.6, 8)
    lay(x, even(ork), 0.75, 0)
    lay(x, even(shape(high(tape(clip(BEAR, (0.95, 1.4)[n], 3.6), 0.45), 60), e)), 0.78, -2)
    lay(x, even(shape(high(tape(clip(LION, (4.0, 14.0)[n], None), 0.5), 60), e)), 0.76, -3)
    lay(x, even(shape(band(tape(clip("nri-AlligatorEVER1.mp3", 8.4, None), 0.5), 35, 300), e)), 0.75, -4)
    lay(x, even(choir((38, 41)[n] + 7, 2.2, 6210 + n, 5, "m", ("pp", "straight"), "ou", attack=0.5, release=1.0).mean(1)), 0.5, -10)
    lay(x, even(die(onset(clip(("gong_scrape_mf", "gong_f")[n], speed=0.6)), 2.3, 0.8)), 0.6, -12)
    return within(drive(x, 5), "nave", -12, 1.8)[: n_of(3.4)]


group("Ground")


@sound("warn", 2, -30, pitch=0.04, reach=30, most=2, gap=0.12, soft=True)
def warn(n):
    """Something dark draws near: a swell that breaks off."""
    long = 0.55
    e = curve([(0, 0), (0.3, 0.4), (0.46, 1), (long, 0)]) ** 1.2
    low_ = band(tape(clip(("bass-arco_f1_f_up", "bass-arco_g1_f_up")[n], 0.3, None), 0.8), 60, 900)
    metal = high(clip("susCymb1_cresc_1.5s", 0.6, None, 0.5), 200)
    breath = rush(long, [(0, 180), (0.46, 700), (long, 400)], [(0, 1), (long, 1)], 6300 + n, 1.3)
    cut = lambda y: np.pad(y, (0, max(0, len(e) - len(y))))[: len(e)] * e
    return mix((cut(low_), 0, 0), (cut(low(metal, 3000)), 0, -8), (cut(breath), 0, -3))
