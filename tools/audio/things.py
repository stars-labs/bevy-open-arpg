"""What is found, opened, worn and pressed; the hero's own moments."""
from dsp import *
from hits import KNOCKS, SWORDS, air
from listing import group, sound
from magic import ice, rubble, rush, sparks
from moves import cloth_rub
from souls import bronze, shape
from voices import choir, ghost

GOLD = "349275", "349276", "349279", "349281", "349283"  # coins that fall on coins


def coin(r, speed=None):
    x = event(GOLD[int(r.integers(0, 5))], 0, 0.4, speed or r.uniform(0.62, 0.82))
    return die(low(high(x, 500), 9000), 0.35, r.uniform(0.04, 0.08))


def clank(r, tau=0.05):
    """A sword or a buckle that touches stone."""
    x = clip(SWORDS[int(r.integers(0, 8))], speed=r.uniform(0.7, 0.9))
    return die(low(high(x, 700), 8000), 0.4, tau)


def handbell(midi, seconds, tau):
    """A soft metal bar (hand chimes of VCSL), an octave or two below where it was recorded."""
    name, own = min((("sus_D4_r01_main", 74), ("sus_A4_r01_main", 81), ("sus_F#4_r01_main", 78), ("sus_D3_r01_main", 62)), key=lambda p: abs(p[1] - 12 - midi))
    return die(onset(clip(name, speed=2 ** ((midi - own) / 12))), seconds, tau)


# --- loot ---------------------------------------------------------------------------------


group("Loot and places")


@sound("coins", 3, -29, pitch=0.07, reach=20, most=3, gap=0.05)
def coins(n):
    r, x = dice(8000 + n), blank(0.8)
    at = 0.0
    for k in range((5, 4, 6)[n]):
        lay(x, even(coin(r)), at, -1.2 * k + r.uniform(-3, 0))
        at += r.uniform(0.035, 0.085)
    purse = die(low(event("411743", n, 0.2, 0.8), 1800), 0.16, 0.05)
    lay(x, even(purse), 0.0, -5)
    lay(x, even(die(clip(KNOCKS[n], speed=0.8), 0.08, 0.02)), 0.0, -10)
    return within(x, "ruin", -21, 0.4)


@sound("drop_plain", 2, -31, pitch=0.07, reach=20, most=4, gap=0.04)
def drop_plain(n):
    r, x = dice(8100 + n), blank(0.6)
    lay(x, even(die(low(event(("187136", "346694")[n], 0, 0.3, (1.3, 1.25)[n]), 2200), 0.2, 0.045)), 0, 0)
    lay(x, even(clank(r)), 0.002, -5)
    at, step, gain = 0.11, 0.075, -6.0
    for _ in range(3):  # it comes to rest
        lay(x, even(clank(r, 0.03)), at, gain)
        lay(x, even(die(high(clip(KNOCKS[int(r.integers(0, 6))], speed=1.2), 300), 0.07, 0.015)), at, gain)
        at, step, gain = at + step, step * 0.62, gain - 4
    lay(x, even(shape(cloth_rub(0.3, 8110 + n), [(0, 0), (0.03, 1), (0.3, 0)])), 0.02, -12)
    return within(x, "ruin", -19, 0.45)


@sound("drop_magic", 1, -28, pitch=0.03, reach=28, most=3, gap=0.06)
def drop_magic(n):
    x = blank(1.3)
    lay(x, even(drop_plain(0)), 0, -3)
    for k, (m, at) in enumerate(((62, 0.05), (69, 0.13))):
        lay(x, even(handbell(m, 1.1, 0.28)), at, -4 - 2 * k)
    lay(x, even(high(ice(dice(8200), speed=0.8), 1500)), 0.04, -14)
    lay(x, even(shape(high(ghost(74, 0.9, 8210), 300), [(0, 0), (0.1, 1), (0.8, 0)])), 0.05, -13)
    return within(x, "crypt", -15, 1.0)


@sound("drop_rare", 1, -25, pitch=0.02, reach=40, most=2, gap=0.1)
def drop_rare(n):
    x = blank(1.9)
    lay(x, even(drop_plain(1)), 0, -4)
    lay(x, even(die(onset(clip("EthnicLargeHand_hit_mp_1", speed=0.8)), 0.4, 0.1)), 0, -5)
    for k, (m, at) in enumerate(((50, 0.04), (57, 0.12), (62, 0.20), (65, 0.28))):
        lay(x, even(handbell(m, 1.6, 0.45)), at, (-3, -4, -3, -6)[k])
    lay(x, even(shape(high(ghost(69, 1.4, 8310), 300), [(0, 0), (0.25, 1), (1.4, 0)])), 0.08, -12)
    lay(x, even(high(sparks(0.8, 34, 8320), 2500)), 0.05, -19)
    return within(x, "crypt", -13, 1.4)


@sound("drop_legend", 1, -19, reach=70, most=1, gap=0.3)
def drop_legend(n):
    """The bell of a lost cathedral answers from below."""
    x = blank(3.0)
    lay(x, even(die(onset(clip("BDrumNew_hit_v5_rr1_Sum", speed=0.8)), 0.8, 0.2)), 0, -3)
    lay(x, even(die(onset(clip("chimes_D3_ff_rr1", speed=0.5)), 2.8, 0.9)), 0, 0)
    lay(x, even(bronze(146.8, 2.6, 8400, 0.7)), 0, -5)
    lay(x, even(drop_plain(0)), 0, -11)
    for m, sex, gain in ((50, "m", -3), (57, "m", -4), (62, "m", -4), (66, "f", -6), (69, "f", -7)):
        lay(x, even(choir(m, 2.3, 8410 + m, 4, sex, ("forte", "straight"), "ao", attack=0.35, release=1.3).mean(1)), 0.08, gain - 2)
    for k, (m, at) in enumerate(((62, 0.3), (69, 0.42), (74, 0.54), (78, 0.66))):
        lay(x, even(handbell(m, 1.8, 0.5)), at, -8 - k)
    lay(x, even(high(sparks(1.5, 26, 8420), 2500)), 0.1, -21)
    return within(drive(x, 2), "nave", -13, 1.8)[: n_of(3.0)]


@sound("pick", 2, -30, pitch=0.06, most=2, gap=0.05)
def pick(n):
    r = dice(8500 + n)
    grab = die(band(event("411743", 1 + n, 0.2, 1.0), 200, 4000), 0.16, 0.04)
    rub = shape(cloth_rub(0.24, 8510 + n, 5000), [(0, 0), (0.015, 1), (0.24, 0)])
    buckle = die(high(clip("386172", speed=(0.8, 0.95)[n]), 900), 0.12, 0.025)
    x = mix((grab, 0, 0), (rub, 0.01, -4), (buckle, 0.055, -7), (clank(r, 0.03), 0.06, -12))
    return within(x, "ruin", -26, 0.25)


@sound("equip_steel", 2, -27, pitch=0.05, most=2, gap=0.08)
def equip_steel(n):
    r = dice(8600 + n)
    slide = high(shape(tape(clip(("259547", "336981")[n], 0.02), 0.72), [(0, 0), (0.04, 0.5), (0.2, 1), (0.3, 0)]), 900)
    lock = die(high(clip("386196", speed=(1.05, 0.92)[n]), 250), 0.3, 0.05)
    ring_ = die(high(clip(SWORDS[n], speed=0.8), 1500), 0.7, 0.16)
    strap = shape(cloth_rub(0.35, 8610 + n), [(0, 0), (0.03, 1), (0.35, 0)])
    knock = die(clip("Cajon_hit1_f_rr1", speed=1.0), 0.12, 0.03)
    x = mix((slide, 0, -3), (strap, 0, -6), (lock, 0.23, 0), (knock, 0.23, -4), (ring_, 0.23, -8), (clank(r), 0.31, -10))
    return within(x, "ruin", -24, 0.4)


@sound("equip_cloth", 2, -30, pitch=0.05, most=2, gap=0.08)
def equip_cloth(n):
    one = shape(cloth_rub(0.3, 8700 + n, 4500), [(0, 0), (0.02, 1), (0.12, 0.5), (0.3, 0)])
    two = shape(cloth_rub(0.3, 8710 + n, 4500, 0.9), [(0, 0), (0.05, 1), (0.3, 0)])
    pull = die(band(event("411743", 3 + n, 0.25, 0.75), 150, 2500), 0.2, 0.06)
    buckle = die(high(clip("386172", speed=(0.7, 0.8)[n]), 800), 0.12, 0.025)
    x = mix((one, 0, 0), (pull, 0.02, -3), (two, 0.17, -2), (buckle, 0.33, -8))
    return within(x, "ruin", -27, 0.3)


# --- places -----------------------------------------------------------------------------------


@sound("chest", 1, -24, pitch=0.03, reach=30, most=2, gap=0.2)
def chest(n):
    """An iron lock, a heavy lid, dust."""
    x = blank(2.0)
    lay(x, even(die(high(clip("386196", speed=1.25), 300), 0.3, 0.05)), 0, -2)
    lay(x, even(die(clip("Cajon_hit1_f_rr2", speed=0.9), 0.15, 0.04)), 0, -4)
    lay(x, even(die(high(clip("386172", speed=0.7), 600), 0.15, 0.03)), 0.09, -6)
    lid = high(clip("104096", 0.55, None, 0.62), 160)
    lay(x, even(shape(lid, [(0, 0), (0.1, 0.8), (0.5, 1), (0.95, 0.5), (1.1, 0)])), 0.17, -4)
    lay(x, even(shape(low(rubble(1.0, 26, 8800, size=0.5), 3000), [(0, 0), (0.2, 1), (1.0, 0.2)])), 0.2, -15)
    lay(x, even(die(low(event("187136", 0, 0.4, 0.75), 1600), 0.35, 0.09)), 1.18, 0)
    lay(x, even(die(onset(clip("Cajon_hit2_f_rr1", speed=0.6)), 0.3, 0.07)), 1.18, -2)
    lay(x, even(die(high(clip("386196", speed=0.8), 250), 0.35, 0.07)), 1.185, -9)
    return within(drive(x, 3), "crypt", -17, 0.9)


@sound("shrine", 1, -21, pitch=0.02, reach=40, most=2, gap=0.3)
def shrine(n):
    """Old stone wakes: a fifth of low voices, a bell, warm air."""
    x = blank(2.9)
    lay(x, even(die(low(event("369981", 1, 0.4, 0.7), 2500), 0.4, 0.1)), 0, -5)
    lay(x, even(die(onset(clip("gong_mf", speed=0.75)), 2.6, 0.8)), 0.0, -7)
    lay(x, even(bronze(293.7, 2.4, 8900, 0.6)), 0.05, -8)
    for m, sex, gain in ((50, "m", 0), (57, "m", -1), (62, "mf", -4), (69, "f", -8)):
        lay(x, even(choir(m, 2.4, 8910 + m, 4, sex, ("pp", "straight"), "oa", attack=0.35, release=1.4).mean(1)), 0.0, gain - 1)
    warm = rush(2.0, [(0, 260), (0.5, 900), (2.0, 300)], [(0, 0), (0.4, 1), (2.0, 0)], 8950, 0.9, -4)
    lay(x, even(warm), 0.05, -7)
    return within(x, "nave", -13, 1.8)[: n_of(3.0)]


@sound("seal_break", 1, -16, pitch=0.02, reach=60, most=1, gap=0.3)
def seal_break(n):
    """Something that was bound for a hundred years tears loose."""
    r, x = dice(9000), blank(3.0)
    lay(x, even(die(onset(clip("bdrum_fff_rr1", speed=0.7)), 1.2, 0.28)), 0, 0)
    lay(x, even(die(high(event("174941", 0, 0.3, 0.7), 500), 0.3, 0.06)), 0, -2)
    lay(x, even(die(high(event("369981", 0, 0.5, 0.75), 80), 0.5, 0.12)), 0, -1)
    for _ in range(9):
        lay(x, even(ice(r, speed=r.uniform(0.35, 0.7))), 0.02 + 0.9 * r.beta(1, 3), r.uniform(-12, -5))
    lay(x, even(rubble(1.6, 24, 9010, curve([(0, 1), (0.6, 0.5), (1.6, 0)]))), 0.05, -8)
    out_ = rush(1.5, [(0, 300), (0.25, 2600), (1.5, 350)], [(0, 0), (0.05, 1), (0.4, 0.6), (1.5, 0)], 9020, 0.9)
    lay(x, even(out_), 0.02, -4)
    for k, m in enumerate((50, 57, 63)):  # voices that were in it, and leave
        v = tape(ghost(m + 5, 2.6, 9030 + k, "mf"), curve([(0, 0.7), (0.5, 1.0), (1.8, 1.25)]))
        lay(x, even(shape(high(v, 150), [(0, 0), (0.15, 1), (0.7, 0.6), (1.7, 0)])), 0.06 + 0.05 * k, -6 - k)
    lay(x, even(die(onset(clip("gong_f", speed=0.55)), 2.6, 0.7)), 0, -7)
    return within(drive(x, 5), "nave", -13, 1.8)[: n_of(3.1)]


@sound("gate", 1, -18, reach=70, most=1, gap=1)
def gate(n):
    """A wheel of stone and bronze, four paces high, rolls aside."""
    long, x = 3.7, blank(5.6)
    slow = lambda name, a, speed: band(tape(clip(name, a), speed), 70, 5000)
    move = curve([(0, 0), (0.25, 0.9), (1.0, 0.8), (2.2, 1), (3.3, 0.9), (long, 0)])

    def fill(make, seed):
        """Enough pieces of a scraping stone for the whole way."""
        out, at, r = blank(long + 2), 0.0, dice(seed)
        while at < long:
            y = make(r)
            y = fade(y, 0.12, 0.25)
            lay(out, y / (np.sqrt((y**2).mean()) + 1e-9), at)
            at += max(0.2, len(y) / SR - 0.3)
        return out[: n_of(long)]

    stone = fill(lambda r: slow("390858", 0.05, r.uniform(0.32, 0.45)), 9100)
    grit = fill(lambda r: slow(("340510", "340512")[int(r.integers(0, 2))], 0.05, r.uniform(0.38, 0.6)), 9101)
    judder = 0.55 + 0.45 * low(noise(long, 9102), 7)[: n_of(long)] / 0.02
    judder = np.clip(judder, 0.15, 1.6)
    lay(x, even(die(high(clip("386196", speed=0.55), 120), 0.6, 0.1)), 0, -3)
    lay(x, even(die(onset(clip("bdrum_muted_fff_rr1", speed=0.7)), 0.6, 0.12)), 0, -2)
    lay(x, even(stone * move * judder), 0.12, 0)
    lay(x, even(grit * move * np.roll(judder, 3000)), 0.12, -5)
    lay(x, even(rumble(long, 9103, 32, 120) * move * np.sqrt(judder)), 0.12, 0)
    moan = tape(clip("gong_scrape_mf"), curve([(0, 0.30), (1.4, 0.42), (2.6, 0.34), (long, 0.28)]))
    lay(x, even(shape(band(moan, 90, 2200), [(0, 0), (0.6, 0.7), (2.0, 1), (long, 0)])), 0.2, -6)
    chain = clip("chain_grind", 0, None, 0.62)
    lay(x, even(shape(high(np.tile(chain, 4)[: n_of(long)], 700), [(0, 0), (0.3, 1), (3.2, 0.8), (long, 0)])), 0.12, -14)
    lay(x, even(rubble(long, 12, 9104, move)), 0.2, -11)
    end = 0.12 + long  # it falls into its bed
    lay(x, even(die(onset(clip("bdrum_fff_rr1", speed=0.62)), 1.4, 0.3)), end, 3)
    lay(x, even(die(high(event("369981", 0, 0.6, 0.6), 60), 0.6, 0.14)), end, 2)
    lay(x, even(die(onset(clip("gong_f", speed=0.5)), 1.7, 0.6)), end, -7)
    lay(x, even(rubble(1.0, 20, 9105, curve([(0, 1), (1.0, 0)]))), end + 0.05, -8)
    return within(drive(x, 4), "nave", -15, 1.6)[: n_of(5.4)]


group("Hero")


@sound("portal", 1, -22, pitch=0.03, reach=40, most=2, gap=0.3)
def portal(n):
    long, x = 1.7, blank(2.4)
    turn = 0.6 + 0.4 * np.sin(2 * np.pi * np.cumsum(curve([(0, 3), (long, 9)])) / SR)
    whirl = rush(long, [(0, 240), (0.9, 1300), (1.3, 1700), (long, 300)], [(0, 0), (0.7, 0.7), (1.2, 1), (long, 0)], 9200, 1.6) * turn
    lay(x, even(whirl), 0, 0)
    back = clip("gong_f", 0, 2.4, 1.1)[::-1][-n_of(1.25) :]
    lay(x, even(fade(back, 0.3, 0.02)), 0, -5)
    for k, m in enumerate((50, 57, 62)):
        v = tape(ghost(m, 2.6, 9210 + k, "mf"), curve([(0, 0.8), (1.2, 1.0), (long, 0.9)]))
        lay(x, even(shape(high(v, 120), [(0, 0), (0.8, 0.8), (1.2, 1), (long, 0)])), 0, -5 - k)
    lay(x, even(die(onset(clip("EthnicLargeHand_hit_f_1", speed=0.6)), 0.6, 0.14)), 1.25, 0)
    lay(x, even(die(onset(clip("386380", speed=0.6)), 0.5, 0.12)), 1.25, -5)
    lay(x, even(high(sparks(0.9, 40, 9220), 2000)), 1.27, -15)
    return within(drive(x, 3), "nave", -14, 1.3)[: n_of(2.7)]


group("Loot and places")


@sound("page", 2, -31, pitch=0.06, most=2, gap=0.08)
def page(n):
    """A leaf of old parchment is turned."""
    long = (0.42, 0.36)[n]
    leaf = band(clip(("82380", "82381")[n], speed=0.78), 300, 6500)
    flap = air(long, 500, (1700, 1400)[n], 450, 9300 + n, q=0.8, peak=0.4)
    fall_ = die(band(event("411743", 4 + n, 0.15, 1.1), 250, 3000), 0.12, 0.03)
    x = mix((shape(leaf, [(0, 0), (0.05, 1), (0.2, 0.5), (0.3, 0.8), (long, 0)]), 0, 0), (flap, 0, -5), (fall_, long * 0.8, -4))
    return within(x, "ruin", -27, 0.3)


# --- the hero --------------------------------------------------------------------------------


group("Hero")


@sound("potion", 1, -26, pitch=0.04, most=1, gap=0.2)
def potion(n):
    x = blank(1.7)
    lay(x, even(die(band(event("347353", 0, 0.12, 0.8), 200, 5000), 0.1, 0.03)), 0, -7)
    lay(x, even(die(high(clip("378867", speed=1.1), 400), 0.25, 0.05)), 0.03, -10)
    for k, at in enumerate((0.16, 0.40)):
        lay(x, even(die(low(event("418853", k, 0.24, 0.82), 1800), 0.22, 0.06)), at, -1 - k)
    warm = choir(50, 1.2, 9400, 4, "m", ("pp",), "o", attack=0.3, release=0.8).mean(1) + 0.7 * choir(57, 1.2, 9401, 4, "m", ("pp",), "o", attack=0.35, release=0.8).mean(1)
    lay(x, even(warm), 0.42, -5)
    lay(x, even(rush(1.0, [(0, 300), (0.3, 1100), (1.0, 500)], [(0, 0), (0.25, 1), (1.0, 0)], 9410, 1.2)), 0.42, -10)
    return within(x, "crypt", -19, 0.7)


@sound("level_up", 1, -19, most=1, gap=0.5)
def level_up(n):
    """A warm chord, and the bell of the camp."""
    x = blank(3.2)
    lay(x, even(die(onset(clip("BDrumNew_hit_v3_rr1_Sum", speed=0.9)), 0.8, 0.2)), 0, -6)
    lay(x, even(die(onset(clip("TB_hit_D4_v4_2")), 3.0, 0.9)), 0, -3)
    lay(x, even(die(onset(clip("TB_hit_A4_v2_1")), 2.6, 0.8)), 0.16, -8)
    chord = ((38, "m", -2), (50, "m", 0), (57, "m", -1), (62, "mf", -2), (66, "f", -3), (69, "f", -5))
    for m, sex, gain in chord[1:]:
        lay(x, even(choir(m, 2.6, 9500 + m, 5, sex, ("forte", "straight"), "ao", attack=0.16, release=1.6).mean(1)), 0.0, gain - 2)
    for k, m in enumerate((62, 66, 69, 74)):
        lay(x, even(handbell(m, 1.8, 0.5)), 0.08 + 0.09 * k, -10)
    return within(x, "nave", -12, 1.8)[: n_of(3.3)]


@sound("low_life", 1, -30, most=1, turns=True)
def low_life(n):
    """The own heart, four beats."""
    beat, x = 0.96, blank(4 * 0.96)
    for k in range(4):
        one = low(die(onset(clip(("HDrumL_HitMuted_v3_rr1_Sum", "HDrumL_HitMuted_v3_rr2_Sum")[k % 2], speed=0.52)), 0.4, 0.07), 260)
        two = low(die(onset(clip("HDrumL_HitMuted_v2_rr1_Sum", speed=0.6)), 0.3, 0.05), 330)
        lay(x, even(one), 0.04 + k * beat, (0, -1, -0.5, -1.5)[k])
        lay(x, even(two), 0.04 + k * beat + 0.27, -4.5)
        blood = band(noise(0.5, 9600 + k, -4), 90, 420) * curve([(0, 0), (0.08, 1), (0.5, 0)])
        lay(x, even(blood), 0.05 + k * beat, -15)
    return x


@sound("empty", 1, -31, pitch=0.03, most=1, gap=0.25)
def empty(n):
    """Nothing comes: a dry breath over cold coals."""
    knock = lambda speed: low(die(onset(clip("HDrumS_HitMuted_v2_rr1_Sum", speed=speed)), 0.14, 0.03), 900)
    breath = rush(0.3, [(0, 900), (0.3, 420)], [(0, 0), (0.03, 1), (0.3, 0)], 9700, 1.0)
    return within(mix((knock(0.8), 0, 0), (knock(0.68), 0.09, -3), (breath, 0.0, -6)), "ruin", -26, 0.3)


@sound("fallen", 1, -18, most=1, gap=1)
def fallen(n):
    """The fire goes out: a chord sinks, a bell says how it ended."""
    x = blank(5.6)
    lay(x, even(die(onset(clip("bdrum_fff_rr1", speed=0.7)), 1.6, 0.4)), 0, -2)
    lay(x, even(die(onset(clip("gong_f", speed=0.6)), 4.5, 1.4)), 0, -6)
    sink = curve([(0, 1.0), (0.9, 1.0), (3.6, 0.89), (6.0, 0.89)], smooth=True)  # a whole tone down, all together
    for m, sex, gain in ((38, "m", -1), (45, "m", -2), (50, "m", -1), (53, "m", -2), (57, "mf", -4), (61, "f", -8)):
        slow = 2 ** ((m - max(m, 43)) / 12)  # nobody sings lower than 43: the lowest voice is played slower
        v = choir(max(m, 43), 4.2 * slow, 9800 + m, 5, sex, ("forte", "straight"), "ao", attack=0.06, release=2.7 * slow).mean(1)
        lay(x, even(tape(v, sink * slow)), 0.02, gain - 2)
    lay(x, even(die(onset(clip("chimes_D3_ff_rr1", speed=0.5)), 3.4, 1.0)), 1.9, -3)
    lay(x, even(die(onset(clip("BDrumNew_hit_v3_rr1_Sum", speed=0.7)), 1.0, 0.25)), 1.9, -7)
    return within(drive(x, 2), "nave", -12, 2.0)[: n_of(5.6)]


@sound("ravens", 3, -26, pitch=0.04, reach=30, most=2, gap=0.5)
def ravens(n):
    """A flock takes off: heavy wing beats that scatter, thin out and are gone; one bird complains."""
    r, x = dice(8900 + n), blank(2.2)
    for bird, near in enumerate((0, -5, -8, -11)):
        at, beat = (0.0, 0.11, 0.21, 0.30)[bird] + r.uniform(0, 0.03), r.uniform(0.155, 0.190)
        for k in range(9):
            seed = 8910 + 100 * n + 10 * bird + k
            # The stroke down pushes the air away, the one up rustles in the feathers.
            push = shape(band(noise(0.12, seed, -4.0), 140, 1100), [(0, 0), (0.010, 1), (0.045, 0.22), (0.12, 0)])
            rustle = shape(high(cloth_rub(0.06, seed, 7000, 1.5), 1800), [(0, 0), (0.006, 1), (0.03, 0.2), (0.06, 0)])
            lay(x, even(push), at, near - 1.8 * k)
            lay(x, even(rustle), at + beat * 0.45, near - 7 - 2.2 * k)
            at += beat * r.uniform(0.94, 1.07)
    call = band(event("yell-RavenBlackSandBasin.mp3", n, 0.42, (1.0, 1.06, 0.93)[n]), 350, 5000)
    lay(x, even(call), 0.34 + 0.1 * n, -5)
    lay(x, even(call), 0.86 + 0.13 * n, -12)
    return within(x, "ruin", -17, 0.7)


# --- interface: stone, iron, leather and parchment, all small -------------------------------------


group("Interface")


@sound("ui_move", 1, -36, pitch=0.04, most=3, gap=0.02)
def ui_move(n):
    tick = die(band(clip(KNOCKS[1], speed=1.5), 400, 4500), 0.05, 0.009)
    leaf = die(band(noise(0.05, 9900), 1500, 5000), 0.05, 0.012)
    return mix((tick, 0, 0), (leaf, 0, -12))


@sound("ui_press", 1, -33, pitch=0.03, most=2, gap=0.03)
def ui_press(n):
    stone = die(low(high(event("389692", 1, 0.08, 0.7), 500), 7000), 0.07, 0.015)
    body = die(onset(clip("Cajon_hit1_f_rr1", speed=1.1)), 0.1, 0.022)
    iron = die(high(clip("386172", speed=0.75), 800), 0.12, 0.022)
    return within(mix((body, 0, 0), (stone, 0, -2), (iron, 0.012, -7)), "ruin", -28, 0.2)


@sound("ui_open", 1, -33, pitch=0.02, most=1, gap=0.05)
def ui_open(n):
    leaf = shape(band(clip("82380", speed=0.7), 250, 5500), [(0, 0), (0.05, 1), (0.4, 0)])
    sweep = air(0.4, 260, 1100, 500, 9910, q=0.9, peak=0.45)
    clasp = die(high(clip("386172", speed=0.65), 500), 0.14, 0.03)
    deep = die(onset(clip("EthnicLargeHand_hit_mp_2", speed=0.8)), 0.25, 0.06)
    return within(mix((clasp, 0, -4), (deep, 0.01, -2), (leaf, 0.02, -1), (sweep, 0.02, -4)), "crypt", -22, 0.5)


@sound("ui_close", 1, -34, pitch=0.02, most=1, gap=0.05)
def ui_close(n):
    leaf = shape(band(clip("82381", speed=0.75), 250, 5000), [(0, 0), (0.03, 1), (0.22, 0)])
    sweep = air(0.26, 700, 900, 240, 9920, q=0.9, peak=0.2)
    shut = die(low(event("187136", 0, 0.25, 1.2), 1500), 0.16, 0.035)
    clasp = die(high(clip("386172", speed=0.6), 500), 0.12, 0.022)
    return within(mix((leaf, 0, -2), (sweep, 0, -4), (shut, 0.13, 0), (clasp, 0.14, -7)), "crypt", -25, 0.4)


@sound("ui_no", 1, -32, pitch=0.02, most=1, gap=0.1)
def ui_no(n):
    knock = lambda speed: low(die(onset(clip("Cajon_hit3_f_rr1", speed=speed)), 0.16, 0.035), 1100)
    wood = lambda speed: die(band(clip(KNOCKS[2], speed=speed), 200, 1800), 0.1, 0.02)
    return within(mix((knock(0.95), 0, -3), (wood(0.75), 0, 0), (knock(0.82), 0.105, -4), (wood(0.62), 0.105, -1)), "ruin", -25, 0.3)


@sound("ui_learn", 1, -27, pitch=0.02, most=2, gap=0.08)
def ui_learn(n):
    x = blank(1.5)
    lay(x, even(die(onset(clip("EthnicLargeHand_hit_mp_1", speed=0.8)), 0.3, 0.07)), 0, -1)
    lay(x, even(die(onset(clip("386380", speed=1.2)), 0.3, 0.05)), 0, -7)
    for k, m in enumerate((50, 57, 62)):
        lay(x, even(handbell(m, 1.3, 0.32)), 0.03 + 0.07 * k, -3 - k)
    lay(x, even(shape(high(ghost(62, 1.0, 9930), 250), [(0, 0), (0.12, 1), (0.9, 0)])), 0.03, -9)
    return within(x, "crypt", -16, 0.9)


@sound("ui_trade", 1, -30, pitch=0.04, most=2, gap=0.06)
def ui_trade(n):
    r, x = dice(9940), blank(0.6)
    for k, at in enumerate((0.0, 0.055, 0.1, 0.17)):
        lay(x, even(coin(r, r.uniform(0.6, 0.75))), at, (0, -2, -1, -5)[k])
    lay(x, even(die(low(event("411743", 2, 0.2, 0.85), 2000), 0.16, 0.045)), 0.0, -3)
    return within(x, "ruin", -26, 0.3)
