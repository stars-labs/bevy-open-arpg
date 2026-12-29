"""Human voices: a choir put together from single singers (VocalSet), and the ghosts that are left of them."""
import csv
import functools

from dsp import *

TONES = Path(__file__).with_name("voices.tsv")  # steady tones in the recordings, measured once: file, start, end, pitch


@functools.lru_cache(maxsize=1)
def tones():
    with open(TONES) as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    return [(r["file"], float(r["start"]), float(r["end"]), float(r["pitch"])) for r in rows]


def fitting(midi, sex, ways, vowels, reach=7.5):
    """The recorded tones near a pitch, the nearest first: (distance, file, start, end, pitch). `sex` may name one singer: "f8"."""
    fit = []
    for file, start, end, pitch in tones():
        who, _, way, vowel = file.split("_")
        if (who == sex if sex[-1].isdigit() else who[0] in sex) and way in ways and vowel in vowels and abs(pitch - midi) <= reach:
            fit.append((abs(pitch - midi), file, start, end, pitch))
    assert fit, f"nobody can sing {midi}"
    return sorted(fit)


@numba.njit(cache=True)
def _sing(x, marks, own, target, pace):
    """Sets one glottal pulse after the other at a new distance. The colour of the vowel stays as it was."""
    y, last = np.zeros(len(target)), len(marks) - 2
    at, where, step = 0.0, 1.0, 1.0
    while at < len(target) - 1:
        i = int(where)
        period = marks[i + 1] - marks[i]
        wide = target[int(at)] * (period / own[i])  # vibrato stays, drift goes
        gain = min(1.0, wide / period)
        for k in range(max(0, int(at - period) + 1), min(len(y), int(at + period) + 1)):
            d = k - at
            p = marks[i] + d
            j = int(np.floor(p))
            if abs(d) < period and 0 < j < len(x) - 2:
                f = p - j
                a, b, c, e = x[j - 1], x[j], x[j + 1], x[j + 2]
                v = b + 0.5 * f * (c - a + f * (2 * a - 5 * b + 4 * c - e + f * (3 * (b - c) + e - a)))
                y[k] += v * gain * (0.5 + 0.5 * np.cos(np.pi * d / period))
        at += wide
        where += step * pace * wide / period
        if where >= last:  # at the end of the breath the way leads back
            where, step = float(last) - 0.001, -1.0
        elif where < 1:
            where, step = 1.0, 1.0
    return y


@functools.lru_cache(maxsize=512)
def breath(file, start, end, pitch):
    """One steady tone, evened out, and the places where its pulses begin."""
    x = high(clip(file, start + 0.08, end - 0.06, a=0.005, b=0.005), 70)
    x = x / np.maximum(body(x, 0.15), 1e-6)
    f = float(hz(pitch))
    y = signal.sosfiltfilt(signal.butter(2, (0.62 * f, 1.5 * f), "band", fs=SR, output="sos"), x)
    i = np.flatnonzero((y[:-1] < 0) & (y[1:] >= 0))
    m = i - y[i] / (y[i + 1] - y[i])
    keep = [m[0]]
    for v in m[1:]:
        if v - keep[-1] > 0.7 * SR / f:
            keep.append(v)
    m = np.array(keep)
    return x, m, uniform_filter1d(np.diff(m), max(3, int(0.3 * f)), mode="nearest")


def singer(midi, seconds, r, sex, ways, vowels):
    """One person holds a tone, or moves from tone to tone: midi is a number or a curve."""
    n = n_of(seconds)
    p = np.full(n, float(midi)) if np.isscalar(midi) else np.interp(np.arange(n) / SR - r.uniform(0, 0.05), np.arange(len(midi)) / SR, midi)
    fit = fitting(float(np.median(p)), sex, ways, vowels)
    _, *tone_ = fit[0 if sex[-1].isdigit() else min(int(r.exponential(5)), len(fit) - 1)]
    x, m, own = breath(*tone_)
    p = p + r.normal(0, 0.06) + wander(seconds, 0.8, int(r.integers(1 << 30)), -0.07, 0.07)[:n]
    return _sing(x, m, own, SR / hz(p), r.uniform(0.75, 1.0))


def choir(midi, seconds, seed, size=8, sex="mf", ways=("pp", "straight"), vowels="ou", wide=0.8, attack=0.5, release=0.8):
    """Several singers on one tone (or one line), spread over the stage."""
    r, out = dice(seed), blank(seconds, True)
    for k in range(size):
        x = singer(midi, seconds, r, sex, ways, vowels) * wander(seconds, 0.7, int(r.integers(1 << 30)), 0.7, 1.0)
        x = fade(x, attack * r.uniform(0.6, 1.0), release * r.uniform(0.6, 1.0))
        out += place(x, wide * ((k + 0.5) / size * 2 - 1) if size > 1 else 0)
    return high(out, 80) * 0.1 / np.sqrt(size)


def ghost(midi, seconds, seed, sex="f", start=0.0):
    """A tone sung while breathing in."""
    r = dice(seed)
    fit = fitting(midi, sex, ("inhaled",), "aou", reach=14)
    _, file, a, b, pitch = fit[int(r.integers(0, min(6, len(fit))))]
    speed = 2 ** ((midi - pitch) / 12)
    x = tape(clip(file, a + 0.05 + start, b, a=0.02, b=0.05), speed)
    return x[: n_of(seconds)]
