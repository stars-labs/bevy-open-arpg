"""Loops: fire and water at their places, and the air of four regions."""
from dsp import *
from listing import group, sound
from magic import TORCH, flame, rubble, sparks
from souls import bronze
from voices import choir

TAIL = 8.0  # what may ring on over the end of a loop


def weave(names, seconds, seed, speed=1.0, over=2.0, stereo=False):
    """One long texture out of short recordings: pieces from random places, each crossing into the next. RMS 1."""
    r, n, k = dice(seed), n_of(seconds), n_of(over)
    out, at, turn = blank(seconds + 40, stereo), 0, int(r.integers(0, len(names)))
    up = np.sin(np.linspace(0, np.pi / 2, k))
    up = up[:, None] if stereo else up
    while at < n:
        x = clip(names[turn % len(names)], speed=speed, stereo=stereo, a=0.01, b=0.01)
        spare = len(x) - int(n_of(over * 2.6))
        x = x[int(r.uniform(0, max(1, spare * 0.5))) :]
        x = x / (np.sqrt((x**2).mean()) + 1e-9)
        x[:k] *= up
        x[-k:] *= up[::-1]
        m = min(len(x), len(out) - at)
        out[at : at + m] += x[:m]
        at, turn = at + len(x) - k, turn + 1
    return out[:n] / (np.sqrt((out[:n] ** 2).mean()) + 1e-9)


def gusts(seconds, rate, seed, sharp=1.5):
    """How hard the wind blows, 0..1, over a loop: the end leads into the start."""
    k = max(5, int(seconds * rate))
    v = dice(seed).uniform(0, 1, k)
    t = np.linspace(0, seconds, k + 1)
    around = np.concatenate([v, v, v, v[:1]])
    where = np.concatenate([t[:-1] - seconds, t[:-1], t[:-1] + seconds, [2 * seconds]])
    e = PchipInterpolator(where, around)(np.arange(n_of(seconds + 5)) / SR)
    return ((e - e.min()) / (e.max() - e.min())) ** sharp


def wind(gust, seed, deep=(110, 260), bright=(500, 1700), hiss=0.35):
    """Open air on both sides: a body that swells and a hiss that comes only with the gusts."""
    long, sides = len(gust) / SR, []
    for s in range(2):
        g = np.roll(gust, n_of(0.3) * s) * wander(long, 0.9, seed + s, 0.75, 1.0)[: len(gust)]
        body = glide(noise(long, seed + 10 + s, -4), deep[0] + (deep[1] - deep[0]) * g, 0.7)
        top = glide(noise(long, seed + 20 + s, -3), bright[0] + (bright[1] - bright[0]) * g, 0.6)
        sides.append(body * (0.25 + 0.75 * g) * 2 + top * g**1.4 * hiss * 2)
    m = noise(long, seed + 30, -6)
    return np.stack(sides, 1) + 0.35 * low(m * (0.3 + 0.7 * gust), 140)[:, None]


def howl(gust, f, seed, side, q=11):
    """Wind in a gap of the masonry: the gap has a pitch, the wind bends it far and lets it go."""
    long = len(gust) / SR
    n = noise(long, seed, -2)
    bend = f * (0.8 + 0.42 * gust + 0.07 * wander(long, 1.1, seed + 1, -1, 1)[: len(gust)])
    x = glide(glide(n, bend, q), bend, 5) + 0.2 * glide(n, bend * 2.02, q)
    return place(x * gust**2.4 * wander(long, 0.5, seed + 2, 0.2, 1)[: len(gust)], side)


class Loop:
    """A bed that crosses into itself, and events whose echoes run over the end."""

    def __init__(self, seconds):
        self.seconds, self.bed, self.events = seconds, blank(seconds + 3, True), blank(seconds + TAIL, True)

    def under(self, x, gain):
        """A texture at a loudness (LUFS)."""
        x = x[: len(self.bed)]
        self.bed[: len(x)] += (x if x.ndim == 2 else x[:, None]) * db(gain - loudness(x))

    def event(self, x, at, side, gain, kind="nave", wet=-6.0, far=6000):
        """Something that happens at a second, in the distance; `gain` is its loudest moment (LUFS)."""
        x = low(high(x, 60), far, 1)
        x = within(place(x * db(gain - momentary(x)), side), kind, wet)
        lay(self.events, x, at)

    def done(self):
        return seamless(self.bed, self.seconds, 2.5) + wrap(self.events, self.seconds)


# --- at their places ------------------------------------------------------------------------


group("Loops with places")


@sound("fire_loop", 1, -27, pitch=0.02, reach=18, most=4, turns=True)
def fire_loop(n):
    """A bowl of iron as wide as a man is tall."""
    long, more = 9.0, 11.0
    flap = 0.55 + 0.45 * low(noise(more, 10000), 11)[: n_of(more)] / 0.02
    roar = band(noise(more, 10001, -5), 55, 420) * np.clip(flap, 0.12, 1.7)
    body_ = band(weave(("87168",), more, 10002), 60, 900)
    gas = flame(TORCH, 0.3, 4.0, 10003, 90, 1400)
    gas = np.concatenate([gas, gas[::-1], gas])[: n_of(more)]
    gas = np.pad(gas, (0, n_of(more) - len(gas)), mode="reflect")
    wood = band(weave(("370938", "150864"), more, 10004), 250, 7000)
    dry = high(weave(("418274", "400407"), more, 10005), 1200)
    x = np.zeros(n_of(more))
    for y, gain in ((roar, 0), (body_, -4), (gas, -8), (wood, -5), (dry, -8)):
        x += y[: len(x)] * db(gain - loudness(y))
    r = dice(10006)
    for k in range(6):  # now and then a knot bursts
        pop = event("164471", int(r.integers(0, 12)), 0.12, r.uniform(0.5, 0.8))
        knock = die(low(event("164471", int(r.integers(0, 12)), 0.12, 0.3), 700), 0.12, 0.03)
        lay(x, even(pop), 1.2 + 1.35 * k + r.uniform(0, 0.8), r.uniform(-12, -6))
        lay(x, even(knock), 1.2 + 1.35 * k + r.uniform(0, 0.8), -12)
    x = seamless(x, long, 1.6)
    x = np.roll(x, -int(np.argmin(uniform_filter1d(np.abs(x), n_of(0.003)))))  # the file begins and ends where it is quietest
    return shave(around(x * db(-20 - loudness(x)), lambda y: compress(y, -15, 3, 0.0005, 0.05)), -5)


@sound("water_loop", 1, -30, pitch=0.02, reach=20, most=4, turns=True)
def water_loop(n):
    """Black water that moves against steps."""
    long, more = 9.0, 11.5
    run = band(weave(("433589_jackthemurray_stream-river-water-up-close",), more, 10100, 0.8), 180, 5200)
    lap = glide(noise(more, 10101, -3), 260 + 700 * gusts(more, 0.9, 10102)[: n_of(more)], 1.1) * gusts(more, 0.9, 10102, 1.8)[: n_of(more)]
    x = run * db(-loudness(run)) + lap * db(-4 - loudness(lap))
    r = dice(10103)
    for k in range(11):
        drop = die(high(event("249930", int(r.integers(0, 6)), 0.3, r.uniform(0.6, 1.0)), 300), 0.28, 0.07)
        lay(x, even(drop), 0.8 + 0.9 * k + r.uniform(0, 0.6), r.uniform(-14, -7))
    return seamless(within(band(x, 170, 7000), "crypt", -14)[: n_of(more)], long, 2.0)


# --- regions ---------------------------------------------------------------------------------------


group("The air of places")


@sound("air_ruins", 1, -34, most=1, turns=True)
def air_ruins(n):
    """Night over broken walls: wind in the gaps, a stone that falls, a bell from somewhere else."""
    a = Loop(40.0)
    g = gusts(40, 0.17, 10200)
    a.under(wind(g, 10210), -20)
    a.under(weave(("432056", "386574", "151853"), 43, 10220, 0.9, 2.5, True), -25)
    a.under(howl(g, 311, 10230, -0.6), -31)
    a.under(howl(np.roll(g, n_of(1.4)), 233, 10240, 0.7), -30)
    for name, at, speed, side, gain in (("407011", 7.0, 0.52, -0.7, -29), ("422859", 15.5, 0.8, 0.5, -27), ("407013", 23.0, 0.44, 0.6, -30)):
        x = clip(name, speed=speed, a=1.5, b=3.0)
        a.event(high(x, 120), at, side, gain, "crypt", -10, 3000)
    toll = mix((bronze(146.8, 7.0, 10250, 1.4), 0, 0), (die(onset(clip("chimes_D3_ff_rr1", speed=0.5)), 7.0, 2.0), 0, -4))
    a.event(toll, 4.5, -0.35, -29, "nave", 2, 1300)
    a.event(toll, 24.6, -0.35, -32, "nave", 3, 1100)
    a.event(rubble(1.3, 9, 10260, curve([(0, 1), (1.3, 0.1)])), 19.2, 0.75, -33, "nave", -2, 3500)
    a.event(high(clip("402464", 1.2, 3.2, 0.7), 150), 33.5, 0.3, -36, "nave", -3, 2200)
    return a.done()


@sound("air_nave", 1, -34, most=1, turns=True)
def air_nave(n):
    """A burnt church without an end: its own dark tone, embers, ash that runs down, and what still sings there."""
    a = Loop(36.0)
    g = gusts(36, 0.14, 10300)
    tone_ = np.stack([band(noise(41, 10310 + s, -6), 36, 170) for s in range(2)], 1)
    a.under(tone_ * (0.6 + 0.4 * g)[:, None], -22)
    a.under(within(wind(g * 0.7, 10320, (150, 330), (400, 900), 0.2), "nave", -4), -26)
    for name, at, speed, side, gain in (("422863", 2.0, 0.42, -0.6, -31), ("422865", 13.0, 0.36, 0.5, -32), ("422866", 22.5, 0.47, 0.1, -31)):
        a.event(clip(name, speed=speed, a=1.0, b=2.0), at, side, gain, "nave", 0, 1800)
    embers = [low(tape(sparks(32, rate, 10330 + k, np.ones(n_of(32))), 0.8), 3000) for k, rate in enumerate((1.6, 1.1))]  # rounder than a fire at one's feet
    a.under(within(place(embers[0], -0.3) + place(embers[1], 0.6), "nave", -5), -36)
    for at, side, long in ((9.0, 0.7, 2.5), (27.5, -0.7, 3.2)):  # ash and grit run down a pillar
        sand = high(clip("245681", 0.5, 0.5 + long, a=0.5, b=long * 0.6), 900)
        a.event(sand, at, side, -37, "nave", -4, 5000)
    beam = high(clip("104096", 0.5, None, 0.4), 90)
    a.event(beam, 16.8, -0.5, -34, "nave", -1, 1500)
    a.event(low(rubble(0.9, 7, 10340), 3000), 31.0, 0.4, -35, "nave", 0, 3000)
    for m, sex, at, gain in ((50, "m", 18.0, -37), (57, "m", 18.8, -39), (69, "f", 20.0, -43)):
        a.event(choir(m, 8.0, 10350 + m, 5, sex, ("pp",), "ou", attack=3.0, release=3.5).mean(1), at, 0.0, gain, "nave", 3, 1500)
    return a.done()


@sound("air_wild", 1, -33, most=1, turns=True)
def air_wild(n):
    """The moor between the ruins: wide wind, dry leaves, something far away that hunts."""
    a = Loop(38.0)
    g = gusts(38, 0.2, 10400, 1.3)
    a.under(wind(g, 10410, (130, 380), (700, 2600), 0.5), -20)
    leaves = band(weave(("390849",), 43, 10420, 0.8, 1.5, True), 700, 6500)
    leaves = compress(leaves * db(-20 - loudness(leaves)), -16, 4, 0.0005, 0.06)  # no single one stands out
    a.under(leaves[: len(g)] * (0.15 + g[: len(leaves)] ** 1.5)[:, None], -30)
    a.under(howl(np.roll(g, n_of(0.8)), 392, 10430, 0.4), -34)
    pack = band(clip("yell-YELLWolves20160111T20ms2.mp3", 1.0, 9.0, a=0.8, b=2.5), 200, 2500)
    a.event(pack, 10.0, -0.75, -33, "nave", 1, 1500)
    raven = band(clip("yell-RavenBlackSandBasin.mp3", 0.0, 4.0, 0.9, a=0.05, b=0.4), 300, 4000)
    a.event(raven, 25.5, 0.8, -35, "nave", -1, 2500)
    a.event(low(clip("nri-Thunder.mp3", 0.0, 9.0, 0.8, a=1.0, b=4.0), 400), 28.0, 0.2, -32, "nave", -4, 350)
    a.event(high(clip("104096", 0.6, None, 0.5), 120), 20.0, 0.5, -36, "ruin", -4, 1600)  # a dead tree
    return a.done()


@sound("air_bastion", 1, -33, most=1, turns=True)
def air_bastion(n):
    """A fortress that stands in the sea: swell, chains, the wind in its towers, and the bell below the water."""
    a = Loop(44.0)
    g = gusts(44, 0.15, 10500)
    a.under(low(weave(("425073", "425072", "425074"), 47, 10510, 0.8, 4.0, True), 3200, 1), -22)
    a.under(wind(g, 10520, (100, 230), (450, 1500), 0.3), -23)
    a.under(howl(g, 262, 10530, 0.6), -31)
    a.under(howl(np.roll(g, n_of(2.1)), 175, 10540, -0.7), -30)
    for name, at, speed, side, gain in (("407013", 5.0, 0.5, -0.6, -31), ("407024", 26.0, 0.3, 0.7, -33)):
        a.event(high(clip(name, speed=speed, a=1.5, b=3.0), 150), at, side, gain, "nave", -6, 2500)
    for at, side, speed, gain in ((9.5, 0.65, 0.5, -34), (22.0, -0.5, 0.42, -35), (37.5, 0.35, 0.55, -34)):
        links = high(clip("chain_grind", speed=speed, a=0.1, b=0.4), 250)
        a.event(links, at, side, gain, "nave", -3, 3500)
    toll = mix((bronze(73.4 * 2, 9.0, 10550, 2.2, 0.25), 0, 0), (low(die(onset(clip("gong_f", speed=0.5)), 8.0, 2.5), 500), 0, -5))
    a.event(toll, 14.0, 0.2, -29, "nave", 3, 900)
    a.event(toll, 34.5, 0.2, -31, "nave", 4, 800)
    r = dice(10560)
    for k in range(7):  # drops in the vaults
        drop = die(high(event("249930", int(r.integers(0, 6)), 0.25, r.uniform(0.7, 1.1)), 500), 0.2, 0.05)
        a.event(drop, 3 + 6 * k + r.uniform(0, 3), r.uniform(-0.9, 0.9), r.uniform(-42, -37), "nave", 2, 5000)
    return a.done()
