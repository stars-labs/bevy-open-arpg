"""An orchestra of real recordings (VSCO 2 CE, VCSL, Karoryfer): players who hold, slide, swell and strike,
and the stage on which they sit."""
import functools
import re
from dataclasses import dataclass

from dsp import *
from voices import choir

NAMES = dict(C=0, D=2, E=4, F=5, G=7, A=9, B=11)


def midi(note):
    """"C#4" to a number; middle C is C4 = 60."""
    m = re.fullmatch(r"([A-Ga-g])([#b]?)(-?\d)", note)
    return NAMES[m[1].upper()] + {"#": 1, "b": -1, "": 0}[m[2]] + 12 * (int(m[3]) + 1)


@dataclass(frozen=True)
class Players:
    """The recordings of one instrument: a pattern of their names, the notes that were recorded (`up` octaves
    below what they sound like), the layers from soft to loud, and how such an instrument speaks."""

    files: str
    notes: str
    layers: tuple = ("",)
    takes: tuple = ("",)
    up: int = 0
    attack: float = 0.12
    release: float = 0.25
    slide: float = 0.06
    vibrato: float = 0.0  # semitones, where the recording has none
    top: float = 16000.0
    exact: bool = True  # the pitch can be measured (not in a tremolo, a mixture stop or a bell)
    alone: bool = False  # one player: every note is one recording, two at once would beat against each other


STRINGS = "C1 E1 G1 B1 D2 F2 A2 C3 E3 G3 B3 D4 F4"
VIOLAS = "C2 E2 G2 B2 D3 F3 A3 C4 E4 G4 B4 D5"
VIOLINS = "G2 A2 B2 D3 A3 C4 E4 G4 B4 D5"
THIRDS = "C1 Eb1 Gb1 A1 C2 Eb2 Gb2 A2 C3 Eb3 Gb3 A3 C4 Eb4 Gb4 A4 C5"
STOPS = "C1 D#1 F#1 A1 C2 D#2 F#2 A2 C3 D#3 F#3 A3 C4 D#4 F#4 A4 C5"
BAND = {
    # held
    "celli": Players("susvib_{n}_{l}_1", STRINGS, ("v1", "v3"), up=1, attack=0.16, release=0.35),
    "violas": Players("ViolaEns_susvib_{n}_{l}_1", VIOLAS, ("v1", "v2"), up=1, attack=0.18, release=0.35),
    "violins": Players("VlnEns_susVib_{n}_{l}", VIOLINS, ("v1", "v2"), up=1, attack=0.18, release=0.35),
    "basses": Players("BKCtbss_SusVib_{n}_{l}_rr1", "F#0 G0 A#0 C1 D1 E1 F#1 G#1 A1 C#2 E2 G#2", ("v1", "v3"), up=1, attack=0.2, release=0.35, top=5000),
    "celli_trem": Players("trem_{n}_{l}_1", "E1 G1 D2 F2 A2 C3 E3 G3 B3 D4 F4", ("v1", "v2"), up=1, attack=0.25, release=0.35, exact=False),
    "violas_trem": Players("Violas_trem_{n}_{l}_rr1", VIOLAS, ("v1", "v2"), up=1, attack=0.25, release=0.35, exact=False),
    "violins_trem": Players("VlnEns_Trem_{n}_{l}", VIOLINS, ("v1", "v2"), up=1, attack=0.25, release=0.35, exact=False),
    "cello": Players("cello-{n}_{l}_{t}", THIRDS, ("p", "mp", "mf", "f"), ("d", "g"), up=1, attack=0.07, release=0.3, slide=0.085, vibrato=0.27, alone=True),
    "horns": Players("MOHorn_sus_{n}_{l}_1", "C1 D#1 G1 A#1 D2 F2 A2 C3", ("v1", "v2", "v3"), up=1, attack=0.09, release=0.25, alone=True),
    "trombones": Players("tenortbn_sus_{n}_{l}_1", "D#1 F1 A#1 D2 F2 C3 D#3 F3", ("v1", "v2", "v3"), up=1, attack=0.07, release=0.2, alone=True),
    "tuba": Players("Tuba3_sus_{n}_{l}_rr1_Mid", "A#0 D#1 F1 A#1 D2 F2", ("v1", "v2", "v3"), up=1, attack=0.08, release=0.2, top=6000, alone=True),
    "bassoon": Players("PSBassoon_{n}_{l}_1", "A#0 C#1 F1 G1 A1 C2 G2 C3 D#3 G3 A3 C4", ("v1", "v2"), up=1, attack=0.06, release=0.15, alone=True),
    "clarinet": Players("DCClar_susLong_{n}_{l}_rr1_sum", "D2 F2 A#2 D3 F3 A#3 D4 F4 A#4 D5", ("v1", "v2", "v3"), up=1, attack=0.1, release=0.2, alone=True),
    "oboe": Players("Oboe_Sus_{n}_{l}_Main", "A#2 D3 F3 A#3 D4 F4 A#4 D5", ("v1", "v3"), up=1, attack=0.06, release=0.15, alone=True),
    "organ": Players("Rode_Man3Open_{n}", STOPS, up=1, attack=0.03, release=0.12, slide=0.0, exact=False),
    "organ_soft": Players("NT5_Man3Quiet_{n}_rr1", STOPS, up=1, attack=0.05, release=0.12, slide=0.0),
    "organ_pedal": Players("Rode_Pedal_{n}", "C1 D#1 F#1 A1 C2 D#2 F#2 A2 C3", attack=0.06, release=0.15, slide=0.0, top=3000, exact=False),
    "bowed_bars": Players("Vibes_bowed_{n}_rr1_Main", "A2 E3 G3 D4 A4 E5", up=1, attack=0.5, release=1.6, slide=0.0),
    # struck
    "celli_short": Players("spic_{n}_{l}_{t}", STRINGS, ("v1", "v2"), ("RR1", "RR2"), up=1),
    "violas_short": Players("Violas_spic_{n}_{l}_{t}", VIOLAS, ("v1", "v2"), ("rr1", "rr2"), up=1),
    "violins_short": Players("VlnEns_Spic_{n}_{l}_{t}", "G2 A2 B2 D3 F#3 A3 C4 E4 G4 B4 D5", ("v1", "v2"), ("rr1", "rr2"), up=1),
    "basses_short": Players("BKCtbss_Spic_{n}_{l}_{t}", "E0 F#0 G0 A#0 C1 D1 E1", ("v1", "v3"), ("rr1", "rr2"), up=1),
    "basses_pluck": Players("BKCtbss_Pizz_{n}_{l}_{t}", "E0 F#0 G0 A#0 C1 E1", ("v1", "v3"), ("rr1", "rr2"), up=1),
    "trombones_short": Players("tenortbn_stac_{n}_{l}_{t}", "A#0 F1 A#1 F2 A#2 D3 F3", ("v1", "v2", "v3", "v4"), ("rr1", "rr2"), up=1),
    "horns_short": Players("MOHorn_stac_{n}_{l}_{t}", "C1 D#1 G1 A#1 D2 F2 A2 C3 D4 F4", ("v1", "v2"), ("rr1", "rr2"), up=1),
    "tuba_short": Players("Tuba3_stac_{n}_{l}_{t}_Sum", "A#0 D#1 F1 A#1 D2 F2 A#2 D3", ("v1", "v2"), ("rr1", "rr2"), up=1),
    "harp": Players("KSHarp_{n}_{l}", "B1 D2 F2 A2 E3 G3 B3 D4 F4 A4 C5 E5 G5 B5 D6", ("mf1", "f1")),
    "chimes": Players("sus_{n}_r01_main", "C3 D3 E3 F#3 G#3 A#3 C4 D4 E4 F#4 G#4 A4 C5 D5", up=1),
    "tubes": Players("TB_hit_{n}_v2_1", "C4 D4 E4 G4 A4 B4 C5 E5", exact=False),
}  # fmt: skip
DRUMS = {  # tuned drums: recording and its pitch, measured
    "timpani": (("Timpani1D", 42.9), ("Timpani2A", 43.3), ("Timpani2B", 45.4), ("Timpani3A", 46.0), ("Timpani3B", 48.0), ("Timpani3C", 50.0)),
}


GAPS = "tenortbn_stac_A#2_v4_rr2", "MOHorn_stac_A#1_v1_rr2"  # not in the library: the first take stands in


# --- one recording --------------------------------------------------------------------------


def tuned(x, about):
    """The pitch of a recording near the one its name says: autocorrelation over several periods."""
    a = min(n_of(0.25), len(x) // 5)
    w = x[a : a + n_of(0.5)]
    w = low(w - w.mean(), 3000)
    f = np.fft.rfft(w * np.hanning(len(w)), 4 * len(w))
    c = np.fft.irfft(np.abs(f) ** 2)
    near, far = SR / hz(about + 0.8), SR / hz(about - 0.8)
    k = max(1, min(8, int(0.06 * SR / far)))
    lags = np.arange(int(near * k), int(far * k) + 2)
    i = int(lags[np.argmax(c[lags])])
    p, q, s = c[i - 1], c[i], c[i + 1]
    lag = (i + 0.5 * (p - s) / (p - 2 * q + s - 1e-12)) / k
    return 69 + 12 * np.log2(SR / lag / 440)


@functools.lru_cache(maxsize=400)
def held(name, about, exact=True):
    """A held tone, its own swell evened out so that the score decides, at 0 LUFS; and its pitch."""
    x = onset(clip(name, stereo=True, b=0.1), -30)
    m = x.mean(1)
    e = body(m, 0.35)
    full = np.percentile(e, 70)
    last = len(e) - int(np.argmax(e[::-1] > full * 0.35))  # where the bow leaves the string
    x, e = x[:last], e[:last]
    x = x * (full / np.maximum(e, full * 0.3))[:, None]
    return x * db(-loudness(x)), tuned(m, about) if exact else about


@functools.lru_cache(maxsize=600)
def struck(name, about, exact=True):
    x = onset(clip(name, stereo=True, b=0.1), -26)
    return x * db(-momentary(x, 0.1)), tuned(x.mean(1), about) if exact else about


def nearest(who, note, turn=0):
    """The recorded note next to the wanted one, as (pattern filled but for the layer, its midi number)."""
    b = BAND[who]
    name = min(b.notes.split(), key=lambda s: abs(midi(s) + 12 * b.up - note))
    return b.files.replace("{n}", name).replace("{t}", b.takes[turn % len(b.takes)]), midi(name) + 12 * b.up


def lasting(x, n):
    """The same tone for longer: its middle is played again, joined where both ends swing alike."""
    k = n_of(0.3)
    while len(x) < n:
        a, b = int(len(x) * 0.3), int(len(x) * 0.88)
        end, reach = x[b - k : b].mean(1), min(1500, a)
        around = x[a - reach : a + reach + k].mean(1)
        fits = signal.correlate(around, end, "valid")
        a += int(np.argmax(fits)) - reach
        w = np.linspace(0, np.pi / 2, k)[:, None]
        x = np.concatenate([x[: b - k], x[b - k : b] * np.cos(w) ** 2 + x[a : a + k] * np.sin(w) ** 2, x[a + k :]])
    return x


# --- a player ------------------------------------------------------------------------------------


def loud(force):
    """How strong (0..1) to dB."""
    return -30 + 30 * np.asarray(force, float)


def hold(who, notes, force, seed=0):
    """One bow or one breath: `notes` are (start, end, midi) in seconds, each tied to the next.
    `force` is a number or a list of (second, 0..1): it chooses the recordings, their colour and the level."""
    b, r = BAND[who], dice(seed)
    n = n_of(notes[-1][1] + b.release)
    t = np.arange(n) / SR
    f = np.full(n, float(force)) if np.isscalar(force) else np.interp(t, *np.array(force, float).T)
    f = np.clip(f + wander(n / SR, 0.7, seed + 1, -0.03, 0.03)[:n], 0.02, 1)
    pitch, shake = np.zeros(n), np.zeros(n)
    for k, (a, e, m) in enumerate(notes):
        i = n_of(a) if k else 0
        s = t[i:] - t[i]
        pitch[i:] = m
        if k and b.slide:
            gap = notes[k - 1][2] - m
            pitch[i:] += gap * (0.5 + 0.5 * np.cos(np.pi * np.clip(s / (b.slide * (1 + 0.08 * abs(gap))), 0, 1)))
        shake[i:] = np.clip((s - 0.22) / 0.5, 0, 1) * np.clip((e - a) / 1.2, 0.3, 1)
    drift = wander(n / SR, 1.5, seed + 2, -0.04, 0.04)[:n]
    if b.vibrato:
        rate = 5.1 + wander(n / SR, 1.3, seed + 3, -0.45, 0.45)[:n]
        wave = np.sin(2 * np.pi * np.cumsum(rate) / SR)
        pitch += b.vibrato * wave * uniform_filter1d(shake, 2000) * (0.55 + 0.6 * f)
        f = np.clip(f + 0.02 * wave * shake, 0, 1)
    pitch += drift
    out, x_ = np.zeros((n, 2)), n_of(0.09)
    layers = b.layers
    where = np.clip(f * 1.15 - 0.1, 0, 1) * (len(layers) - 1)
    for k, (a, _, m) in enumerate(notes):
        i = max(0, n_of(a) - x_ // 2) if k else 0
        j = min(n, n_of(notes[k + 1][0]) + x_ // 2) if k < len(notes) - 1 else n
        files, about = nearest(who, m, seed + k)
        inner = 0 if k == 0 else 0.25 + r.uniform(0, 0.3)
        for q, layer in enumerate(layers):
            share = np.clip(1 - np.abs((where[i:j].mean().round() if b.alone else where[i:j]) - q), 0, 1) * np.ones(j - i)
            if not share.any():
                continue
            x, own = held(files.replace("{l}", layer), about, b.exact)
            speed = 2 ** ((pitch[i:j] - own) / 12)
            x = lasting(x[n_of(inner) :] if len(x) > n_of(inner + 1) else x, int(speed.sum()) + 100)
            y = tape(x, speed)
            y = y * np.sin(share[: len(y)] * np.pi / 2)[:, None]
            w = np.ones(len(y))
            if k:
                w[:x_] *= np.sin(np.linspace(0, np.pi / 2, min(x_, len(w))))[: len(w[:x_])]
            if k < len(notes) - 1:
                w[-x_:] *= np.cos(np.linspace(0, np.pi / 2, min(x_, len(w))))[: len(w[-x_:])]
            out[i : i + len(y)] += y * w[:, None]
    dull = low(out, 1400, 1)
    out = dull + (out - dull) * (0.45 + 0.65 * f)[:, None]
    out = low(high(out, 0.6 * float(hz(min(m for *_, m in notes)))), b.top, 1)
    out *= db(loud(f))[:, None]
    return fade(out, b.attack, b.release * 1.3)


def strike(who, note, force, turn=0, seconds=None, seed=0):
    """A short note: bow thrown on the string, tongue, plucked string or bell."""
    b = BAND[who]
    files, about = nearest(who, note, turn)
    name = files.replace("{l}", b.layers[min(len(b.layers) - 1, int(force * len(b.layers) * 0.999))])
    x, own = struck(name[:-1] + "1" if name in GAPS else name, about, b.exact)
    y = tape(x, 2 ** ((note + dice(seed + turn).normal(0, 0.03) - own) / 12))
    y = low(y, min(b.top, 2500 + 15000 * force), 1) * db(loud(force))
    return fade(y[: n_of(seconds)], 0, min(0.12, seconds * 0.5)) if seconds else y


def timpani(note, force, turn=0, roll=0.0):
    """A kettledrum; `roll` seconds of quick strokes that grow to `force`."""
    name, own = min(DRUMS["timpani"], key=lambda d: abs(d[1] - note))
    layer = ("v2", "v3", "v5")[min(2, int(force * 3))]

    def stroke(k, f):
        x, _ = struck(f"{name}_hit_{layer}_rr{k % 2 + 1}_main", own, False)
        return low(tape(x, 2 ** ((note - own) / 12)), 2500 + 9000 * f, 1) * db(loud(f))

    if not roll:
        return stroke(turn, force)
    r, out, at, k = dice(turn), blank(roll + 3, True), 0.0, turn
    while at < roll:
        lay(out, stroke(k, force * (0.45 + 0.55 * at / roll) * r.uniform(0.93, 1.0)), at)
        at, k = at + r.normal(0.085, 0.006), k + 1
    return fade(out, 0, 1.5)


def drum(name, force, speed=1.0, seconds=None, top=16000):
    """Any recorded percussion; `name` may be a list from soft to loud."""
    names = (name,) if isinstance(name, str) else name
    x, _ = struck(names[min(len(names) - 1, int(force * len(names) * 0.999))], 0, False)
    y = low(tape(x, speed) if speed != 1 else x, min(top, 3000 + 15000 * force), 1) * db(loud(force))
    return fade(y[: n_of(seconds)], 0, seconds * 0.5) if seconds else y


# --- the stage ----------------------------------------------------------------------------------------

SEATS = {  # side -1..1, width of the group 0..1, wet dB, gain dB, and what to take away: below / above (Hz)
    "violins": (-0.45, 0.8, -9, -3, 180, 12000),
    "violas": (0.15, 0.8, -9, -2, 120, 11000),
    "celli": (0.4, 0.8, -10, 0, 60, 11000),
    "basses": (0.5, 0.5, -13, -2, 30, 6000),
    "cello": (0.08, 0.35, -11, 1, 60, 13000),
    "horns": (-0.35, 0.6, -5, -3, 70, 9000),
    "brass": (0.35, 0.7, -6, -3, 35, 11000),
    "wood": (-0.1, 0.5, -7, -4, 60, 12000),
    "choir": (0.0, 1.0, -5, -1, 90, 10000),
    "voice": (-0.12, 0.6, -5, -2, 120, 11000),
    "organ": (0.0, 1.0, -6, -2, 28, 11000),
    "harp": (-0.5, 0.7, -8, -1, 60, 12000),
    "bells": (0.25, 0.8, -4, -1, 90, 12000),
    "timpani": (0.15, 0.7, -8, 2, 35, 9000),
    "drums": (0.0, 0.9, -11, 3, 28, 14000),
    "metal": (-0.2, 1.0, -6, -6, 90, 14000),
}


class Stage:
    """Collects what every group plays and puts it into one room."""

    def __init__(self, seconds, beat, bar=4, tail=9.0, seed=1):
        self.seconds, self.beat, self.bar, self.r = seconds, beat, bar, dice(seed)
        self.groups, self.n, self.count = {}, n_of(seconds + tail), seed * 1000

    def at(self, bar, beat=0.0):
        """Seconds of a beat; bars and beats count from 0."""
        return (bar * self.bar + beat) * self.beat

    def put(self, seat, x, at, gain=0.0):
        out = self.groups.setdefault(seat, np.zeros((self.n, 2)))
        lay(out, x, max(0.0, at + self.r.normal(0, 0.006)), gain)

    def line(self, seat, who, text, bar, force, gain=0.0, late=0.0):
        """Plays a line: "D4:3 C#4 | F4:2 E4 , -:1 …". A number of beats stays until the next one, `-` is a rest,
        `,` a new bow. `force` is a number or a list of (bar, 0..1)."""
        beat, long, tied = 0.0, 1.0, []
        zero = self.at(bar)

        def bow():
            if tied:
                a = tied[0][0]
                self.count += 7
                strength = force if np.isscalar(force) else [(self.at(q) - zero - a, v) for q, v in force]
                x = hold(who, [(s - a, e - a, m) for s, e, m in tied], strength, self.count)
                self.put(seat, x, zero + a + late, gain)
                tied.clear()

        for word in text.split():
            if word == "|":
                continue
            if word == ",":
                bow()
                continue
            name, _, d = word.partition(":")
            long = float(d) if d else long
            if name == "-":
                bow()
            else:
                tied.append((beat * self.beat, (beat + long) * self.beat, midi(name)))
            beat += long
        bow()

    def sing(self, text, bar, force, size=8, sex="mf", vowels="ou", seat="choir", gain=0.0, slide=0.09, wide=0.9):
        """The choir on one line. Soft and loud singers take over from each other as `force` asks.
        A single voice (`size` 1, `sex` one of the singers) sings straight, without vibrato."""
        beat, long, tied, zero = 0.0, 1.0, [], self.at(bar)

        def breathe():
            if not tied:
                return
            a, end = tied[0][0], tied[-1][1]
            n = n_of(end - a + 0.5)
            t = np.arange(n) / SR
            p = np.zeros(n)
            for k, (s, _, m) in enumerate(tied):
                i = n_of(s - a)
                p[i:] = m
                if k:
                    p[i:] += (tied[k - 1][2] - m) * (0.5 + 0.5 * np.cos(np.pi * np.clip((t[i:] - t[i]) / slide, 0, 1)))
            f = np.full(n, float(force)) if np.isscalar(force) else np.interp(t + zero + a, *np.array([(self.at(q), v) for q, v in force], float).T)
            f = np.clip(f, 0.02, 1)
            out = np.zeros((n, 2))
            turn = np.clip(f * 1.3 - 0.2, 0, 1) * np.pi / 2
            for ways, share in ((("pp",), np.cos(turn)), (("forte", "straight"), np.sin(turn))) if size > 1 else ((("straight",), np.ones(n)),):
                if share.max() > 0.05:
                    self.count += 11
                    x = choir(p, n / SR, self.count, size, sex, ways, vowels, wide, attack=0.4, release=0.7)[:n]
                    out[: len(x)] += x * db(-loudness(x)) * share[: len(x), None]
            dull = low(out, 1500, 1)
            out = (dull + (out - dull) * (0.5 + 0.6 * f)[:, None]) * db(loud(f))[:, None]
            self.put(seat, out, zero + a, gain)
            tied.clear()

        for word in text.split():
            if word == "|":
                continue
            if word == ",":
                breathe()
                continue
            name, _, d = word.partition(":")
            long = float(d) if d else long
            if name == "-":
                breathe()
            else:
                tied.append((beat * self.beat, (beat + long) * self.beat, midi(name)))
            beat += long
        breathe()

    def short(self, seat, who, text, bar, force, seconds=None, gain=0.0):
        """Short notes: "D3 D2 D2 C#3! …", `!` for an accent, `.` for a rest; every word lasts one step (`text` starts with
        "/n": n steps a beat)."""
        step, *words = text.split()
        step = 1 / float(step[1:])
        beat = 0.0
        for k, word in enumerate(w for w in words if w != "|"):
            if word != ".":
                f = force if np.isscalar(force) else float(np.interp(self.at(bar, beat), *np.array([(self.at(q), v) for q, v in force], float).T))
                f = f * (1.0 if word.endswith("!") else 0.8) * self.r.uniform(0.95, 1.03)
                for note in word.rstrip("!").split("+"):
                    x = strike(who, midi(note), min(f, 1), k, seconds, self.count)
                    self.put(seat, x, self.at(bar, beat), gain)
            beat += step

    def drums(self, name, pattern, bar, steps, force, speed=1.0, seat="drums", gain=0.0, seconds=None):
        """A pattern of strokes: `X` strong, `x` normal, `o` soft, `.` none; `steps` of them to a beat."""
        k = 0
        for c in pattern.replace("|", "").replace(" ", ""):
            if c != ".":
                beat = k / steps
                f = force if np.isscalar(force) else float(np.interp(self.at(bar, beat), *np.array([(self.at(q), v) for q, v in force], float).T))
                f = min(1, f * {"X": 1.0, "x": 0.82, "o": 0.6}[c] * self.r.uniform(0.95, 1.04))
                self.put(seat, drum(name, f, speed * self.r.uniform(0.985, 1.015), seconds), self.at(bar, beat), gain)
            k += 1

    def swell(self, name, bar, force, seat="metal", speed=1.0):
        """A roll or a cymbal that grows and arrives exactly at a bar."""
        x = drum(name, force, speed)
        self.put(seat, x, self.at(bar) - np.argmax(body(x.mean(1), 0.05)) / SR)

    def mix(self, kind="hall", wet=0.0, loop=True):
        """Everybody in one room; a loop gets back what rings on after its end."""
        dry, send = np.zeros((self.n, 2)), np.zeros((self.n, 2))
        for seat, x in self.groups.items():
            side, width, far, gain, lo, hi = SEATS[seat]
            x = low(high(x, lo), hi, 1) * db(gain)
            m, s = x.mean(1), (x[:, 0] - x[:, 1]) / 2 * width
            y = place(m, side)
            y[:, 0] += s
            y[:, 1] -= s
            dry += y
            send += y * db(far + wet)
        out = dry
        tail = signal.fftconvolve(np.pad(send, ((0, len(room(kind))), (0, 0))), room(kind), axes=0)[: self.n]
        out += tail
        return wrap(out, self.seconds) if loop else out[: self.n]
