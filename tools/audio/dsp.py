"""Signal tools: recordings, filters, envelopes, synthesis, rooms, dynamics, loudness.

Signals are float arrays at 44.1 kHz, mono (n,) or stereo (n, 2). Times are seconds, levels dB.
"""
import functools
import os
import subprocess
from pathlib import Path

import numba
import numpy as np
import soundfile as sf
from scipy import signal
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import maximum_filter1d, minimum_filter1d, uniform_filter1d

SR = 44100
WORK = Path(os.environ.get("SOUND_WORK", Path.home() / ".cache/arpg-sound"))
SOURCES = WORK / "sources"


def db(x):
    return 10 ** (x / 20)


def level(x):
    return 20 * np.log10(np.abs(x) + 1e-12)


def hz(midi):
    return 440.0 * 2 ** ((np.asarray(midi, float) - 69) / 12)


def n_of(seconds):
    return int(round(seconds * SR))


def dice(seed):
    return np.random.default_rng(seed)


# --- recordings ---------------------------------------------------------------


@functools.lru_cache(maxsize=256)
def _read(name, stereo):
    path = SOURCES / str(name)
    if not path.suffix or not path.exists():
        path = path.with_name(path.name + ".wav")
    if path.suffix == ".mp3":
        args = ["ffmpeg", "-v", "error", "-i", str(path), "-f", "f32le", "-ar", str(SR), "-ac", "2", "-"]
        raw = subprocess.run(args, capture_output=True, check=True).stdout
        x, rate = np.frombuffer(raw, np.float32).reshape(-1, 2).astype(float), SR
    else:
        x, rate = sf.read(path, always_2d=True)
    if rate != SR:
        g = np.gcd(rate, SR)
        x = signal.resample_poly(x, SR // g, rate // g, axis=0)
    if not stereo:
        return x.mean(1)
    return x[:, :2] if x.shape[1] > 1 else np.repeat(x, 2, 1)


def clip(name, start=0.0, end=None, speed=1.0, stereo=False, a=0.002, b=0.02):
    """A piece of a recording (see sources.tsv), faded at its ends, its peak at 1."""
    x = _read(name, stereo)[n_of(start) : n_of(end) if end else None]
    x = fade(x, a, b)
    if speed != 1.0:
        x = tape(x, speed)
    return x / (np.abs(x).max() + 1e-9)


@functools.lru_cache(maxsize=None)
def events(name, below=-26.0, gap=0.09):
    """Where something starts in a recording: seconds, the loudest first."""
    x, h = high(_read(name, False), 70), 110
    e = level(np.sqrt(np.add.reduceat(x[: len(x) // h * h] ** 2, np.arange(0, len(x) // h * h, h)) / h))
    before = minimum_filter1d(e, 11, origin=5, mode="nearest")
    found, last = [], -(10**9)
    for i in np.flatnonzero((e - before > 8) & (e > e.max() + below)):
        if i - last > gap * SR / h:
            found.append((-e[i : i + 12].max(), i * h / SR))
        last = i
    return [t for _, t in sorted(found)]


def event(name, which=0, seconds=0.3, speed=1.0, before=0.004, b=None):
    """One of the events in a recording, 0 being the loudest."""
    t = events(name)[which]
    return onset(clip(name, max(0, t - before), t + seconds, speed, b=b or seconds * 0.4))


def onset(x, below=-24.0):
    """Drops what lies before the attack: the first moment within `below` dB of the peak."""
    m = np.abs(x) if x.ndim == 1 else np.abs(x).max(1)
    i = max(0, int(np.argmax(m > m.max() * db(below))) - 12)
    return fade(x[i:], 0.0003, 0)


# --- filters --------------------------------------------------------------------


def _butter(x, f, kind, order):
    f = np.minimum(f, SR * 0.49)
    return signal.sosfilt(signal.butter(order, f, kind, fs=SR, output="sos"), x, axis=0)


def low(x, f, order=2):
    return _butter(x, f, "low", order)


def high(x, f, order=2):
    return _butter(x, f, "high", order)


def band(x, lo, hi, order=2):
    return low(high(x, lo, order), hi, order)


def _biquad(x, b, a):
    return signal.lfilter(np.array(b) / a[0], np.array(a) / a[0], x, axis=0)


def bell(x, f, gain, q=1.0):
    g, w = db(gain / 2), 2 * np.pi * f / SR
    k, c = np.sin(w) / (2 * q), np.cos(w)
    return _biquad(x, [1 + k * g, -2 * c, 1 - k * g], [1 + k / g, -2 * c, 1 - k / g])


def shelf(x, f, gain, top=True):
    """Raises or lowers everything above (`top`) or below a frequency."""
    g, w, s = db(gain / 2), 2 * np.pi * f / SR, 1 if top else -1
    c, k = np.cos(w) * s, np.sin(w) * np.sqrt(2) * np.sqrt(g)
    p, m = g + 1, g - 1
    b = [g * (p + m * c + k), -2 * s * g * (m + p * c), g * (p + m * c - k)]
    a = [p - m * c + k, 2 * s * (m - p * c), p - m * c - k]
    return _biquad(x, b, a)


@numba.njit(cache=True)
def _svf(x, f, q, kind):
    y, a, b = np.empty_like(x), 0.0, 0.0
    for i in range(len(x)):
        g, k = np.tan(np.pi * min(f[i], 0.46)), 1.0 / q[i]
        h = 1.0 / (1.0 + g * (g + k))
        v = x[i] - b
        u = h * a + g * h * v
        w = b + g * h * a + g * g * h * v
        a, b = 2 * u - a, 2 * w - b
        y[i] = w if kind == 0 else (u * k if kind == 1 else x[i] - k * u - w)
    return y


def glide(x, f, q=0.8, kind="band"):
    """A filter whose frequency (and q) may be a curve."""
    f = np.broadcast_to(np.asarray(f, float) / SR, x.shape).copy()
    q = np.broadcast_to(np.asarray(q, float), x.shape).copy()
    return _svf(np.asarray(x, float).copy(), f, q, {"low": 0, "band": 1, "high": 2}[kind])


# --- envelopes and layout -----------------------------------------------------------


def curve(points, n=None, smooth=False):
    """A line (or a smooth curve) through (seconds, value) points."""
    t, v = np.array(points, float).T
    n = n_of(t[-1]) if n is None else int(n)
    at = np.arange(n) / SR
    return PchipInterpolator(t, v)(np.clip(at, t[0], t[-1])) if smooth else np.interp(at, t, v)


def fall(seconds, tau, rise=0.0):
    """Exponential decay with an optional soft start."""
    t = np.arange(n_of(seconds)) / SR
    e = np.exp(-t / tau)
    return e * np.clip(t / rise, 0, 1) ** 0.7 if rise else e


def wander(seconds, rate, seed, lo=0.0, hi=1.0):
    """A smooth random curve that changes about `rate` times a second."""
    n = n_of(seconds)
    k = max(4, int(seconds * rate) + 3)
    return lo + (hi - lo) * PchipInterpolator(np.linspace(0, n, k), dice(seed).uniform(0, 1, k))(np.arange(n))


def die(x, seconds, tau, hold=0.0):
    """Cuts a sound short: it falls away after `hold` seconds."""
    x = x[: n_of(seconds)]
    e = np.exp(-np.maximum(np.arange(len(x)) / SR - hold, 0) / tau)
    return fade(x * e, 0, min(0.02, seconds / 4))


def fade(x, a=0.002, b=0.01):
    x = np.array(x, float)
    i, j = min(n_of(a), len(x)), min(n_of(b), len(x))
    if i:
        w = 0.5 - 0.5 * np.cos(np.linspace(0, np.pi, i))
        x[:i] *= w if x.ndim == 1 else w[:, None]
    if j:
        w = 0.5 + 0.5 * np.cos(np.linspace(0, np.pi, j))
        x[-j:] *= w if x.ndim == 1 else w[:, None]
    return x


def blank(seconds, stereo=False):
    return np.zeros((n_of(seconds), 2) if stereo else n_of(seconds))


def lay(onto, x, at=0.0, gain=0.0):
    """Mixes x into a longer signal at a time and a level; what does not fit is dropped."""
    i = n_of(at)
    if i < 0:
        x, i = x[-i:], 0
    if onto.ndim == 2 and x.ndim == 1:
        x = np.stack([x, x], 1)
    n = min(len(x), len(onto) - i)
    if n > 0:
        onto[i : i + n] += x[:n] * db(gain)
    return onto


def even(x, seconds=0.05):
    """The same sound with its loudest moment at 0 LUFS, so that the levels of layers can be compared."""
    return x * db(-momentary(x, seconds))


def mix(*layers, seconds=None):
    """Layers of (sound, start, level): each is made equally loud first."""
    end = max(at + len(x) / SR for x, at, _ in layers)
    out = blank(min(end, seconds) if seconds else end, any(x.ndim == 2 for x, _, _ in layers))
    for x, at, gain in layers:
        lay(out, even(x), at, gain)
    return out


def place(x, side):
    """Mono to stereo, side from -1 to 1: level and the small delay between two ears."""
    angle, far = (side + 1) * np.pi / 4, int(abs(side) * 0.00035 * SR)
    l, r = x * np.cos(angle), x * np.sin(angle)
    if far:
        late = lambda y: np.concatenate([np.zeros(far), y[:-far]])
        l, r = (late(l), r) if side > 0 else (l, late(r))
    return np.stack([l, r], 1) * np.sqrt(2)


# --- time and pitch --------------------------------------------------------------------

_TAPS, _STEPS = 24, 512
_u = np.arange(-_TAPS // 2 * _STEPS, _TAPS // 2 * _STEPS + 1) / _STEPS
_KERNEL = np.sinc(_u) * np.kaiser(len(_u), 9.0)


@numba.njit(cache=True, fastmath=True)
def _tape(x, pos, squeeze, kernel):
    y, n, half = np.zeros(len(pos)), len(x), 12
    for i in range(len(pos)):
        p, s = pos[i], squeeze[i]
        reach = int(half / s) + 1
        k0, total = int(p), 0.0
        for k in range(max(0, k0 - reach), min(n, k0 + reach + 1)):
            u = abs(p - k) * s
            if u < half:
                j = (u + half) * 512
                m = int(j)
                total += x[k] * (kernel[m] + (j - m) * (kernel[min(m + 1, len(kernel) - 1)] - kernel[m]))
        y[i] = total * s
    return y


def tape(x, speed):
    """Plays x at a speed (a number or a curve of output samples): pitch and length change together."""
    if x.ndim == 2:
        return np.stack([tape(x[:, 0], speed), tape(x[:, 1], speed)], 1)
    if np.isscalar(speed):
        speed = np.full(int(len(x) / speed), float(speed))
    pos = np.cumsum(speed) - speed[0]
    keep = pos < len(x)
    pos, speed = pos[keep], speed[keep]
    return _tape(np.asarray(x, float), pos, np.minimum(1.0, 0.97 / speed), _KERNEL)


# --- synthesis ------------------------------------------------------------------------------


def noise(seconds, seed, slope=0.0):
    """Noise that falls by `slope` dB per octave (0 white, -3 pink, -6 brown), RMS 1."""
    n = n_of(seconds)
    m = max(n, 64) + n % 2 + 1024
    f = np.fft.rfft(dice(seed).standard_normal(m))
    f *= (np.maximum(np.fft.rfftfreq(m, 1 / SR), 25.0) / 1000) ** (slope / 6.02)
    f[0] = 0
    x = np.fft.irfft(f, m)[:n]
    return x / (x.std() + 1e-12)


def tone(f, seconds=None, phase=0.0):
    """A sine; f may be a curve."""
    if np.isscalar(f):
        f = np.full(n_of(seconds), float(f))
    return np.sin(2 * np.pi * np.cumsum(f) / SR + phase)


def thump(f, seconds, tau, start=2.2, bend=0.018, drive=1.6):
    """The body of a blow: a low tone that starts high, drops within a few hundredths and dies away."""
    t = np.arange(n_of(seconds)) / SR
    y = tone(f * (1 + (start - 1) * np.exp(-t / bend)), phase=0.35) * np.exp(-t / tau)
    y = np.tanh(drive * y) / np.tanh(drive)
    return fade(y, 0.0006, seconds * 0.3)


def rumble(seconds, seed, lo=30, hi=110):
    """The low noise of moving masses."""
    x = band(noise(seconds, seed, -6), lo, hi)
    return x / np.abs(x).max()


def ring(partials, seconds, seed=0, beat=0.002):
    """Struck solid: decaying partials (Hz, seconds, dB), each a close pair, so that it shimmers."""
    r, t, y = dice(seed), np.arange(n_of(seconds)) / SR, blank(seconds)
    for f, tau, gain in partials:
        if f > 18500:
            continue
        for part, off in ((1.0, 0.0), (0.55, beat * r.uniform(0.3, 1.7))):
            y += db(gain) * part * np.exp(-t / tau) * np.sin(2 * np.pi * f * (1 + off) * t + r.uniform(0, 6.28))
    return fade(y, 0.0004, seconds * 0.25)


def grains(seconds, rate, seed, make, shape=None):
    """Many small events: `rate` a second, each made by make(dice). Where the curve `shape` (0..1) is low, they are rare and soft."""
    r, y = dice(seed), blank(seconds)
    for _ in range(r.poisson(seconds * rate)):
        at = r.uniform(0, seconds)
        there = 1.0 if shape is None else shape[min(len(shape) - 1, n_of(at))]
        if r.uniform() < there:
            lay(y, make(r) * there, at)
    return y


# --- rooms ------------------------------------------------------------------------------------

ROOMS = {  # seconds of decay below 200 Hz and at 8 kHz, size, wait before the tail, darkness (Hz), first walls
    "ruin": (1.10, 0.45, 0.8, 0.018, 5200, 1.0),  # broken walls under the open sky
    "crypt": (1.60, 0.70, 0.5, 0.010, 6000, 0.8),
    "nave": (4.60, 1.40, 1.7, 0.035, 4800, 0.6),
    "hall": (2.70, 1.25, 1.2, 0.024, 7500, 0.5),  # for the music
}


@functools.lru_cache(maxsize=16)
def room(kind):
    """The answer of a stone room to a click: first walls, then a tail that loses its brightness first."""
    deep, bright, size, wait, dark, walls = ROOMS[kind]
    n = n_of(deep * 1.25 + wait)
    t = np.arange(n) / SR
    out = np.zeros((n, 2))
    edges = [40, 110, 220, 450, 900, 1800, 3600, 7200, 15000]
    for side in range(2):
        for b, (lo, hi) in enumerate(zip(edges, edges[1:])):
            share = b / (len(edges) - 2)
            last = deep * (bright / deep) ** (share**1.4)
            w = band(dice(97 * side + 13 * b + 5).standard_normal(n), lo, hi)
            out[:, side] += w * 10 ** (-3 * t / last)
    out *= (np.clip((t - wait) / (0.05 * size), 0, 1) ** 1.5)[:, None]
    out /= np.sqrt((out**2).sum(0).mean())
    r = dice(len(kind) * 7 + 1)
    for _ in range(int(14 * size) + 10):
        d = wait * 0.35 + r.uniform(0.002, 0.070) * size
        g, q, i = walls * r.uniform(0.3, 1.0) * np.exp(-d / (0.045 * size)) * 0.5, r.uniform(-0.9, 0.9), n_of(d)
        wall = low(np.eye(1, 40)[0], r.uniform(2500, 7000), 1) * r.choice([-1, 1]) * g
        out[i : i + 40, 0] += wall * np.cos((q + 1) * np.pi / 4)
        out[i + 7 : i + 47, 1] += wall * np.sin((q + 1) * np.pi / 4)
    out = low(high(out, 170), dark, 1)
    return out / np.sqrt((out**2).sum(0).mean())


def within(x, kind, wet=-16.0, tail=None):
    """Puts a sound into a room. Mono stays mono. `tail` cuts the room short (seconds)."""
    r = room(kind)
    if tail:
        r = fade(r[: n_of(tail)], 0, tail * 0.5)
    if x.ndim == 1:
        out = signal.fftconvolve(x, r.mean(1) * np.sqrt(2)) * db(wet)
    else:
        out = signal.fftconvolve(x, r, axes=0) * db(wet)
    out[: len(x)] += x
    return out


# --- dynamics -------------------------------------------------------------------------------------


@numba.njit(cache=True)
def _follow(x, up, down):
    y, v = np.empty_like(x), x[0]
    for i in range(len(x)):
        v = x[i] + (v - x[i]) * (up if x[i] > v else down)
        y[i] = v
    return y


def follow(x, attack, release):
    """The level of a signal over time, in dB."""
    m = np.abs(x) if x.ndim == 1 else np.sqrt((x**2).mean(1))
    e = _follow(m, np.exp(-1 / (attack * SR)), np.exp(-1 / (release * SR)))
    return 20 * np.log10(e + 1e-9)


def body(x, seconds):
    """The strength (RMS) of a mono signal around every moment."""
    return np.sqrt(np.maximum(uniform_filter1d(x**2, n_of(seconds), mode="nearest"), 0)) + 1e-9


def _apply(x, gain):
    return x * (db(gain) if x.ndim == 1 else db(gain)[:, None])


def compress(x, threshold=-18.0, ratio=2.5, attack=0.008, release=0.12):
    return _apply(x, -np.maximum(follow(x, attack, release) - threshold, 0) * (1 - 1 / ratio))


def snap(x, attack=4.0, body=0.0):
    """Makes the start of every event stronger or softer, and what follows it longer or shorter (dB)."""
    quick, slow = follow(x, 0.0005, 0.030), follow(x, 0.025, 0.060)
    start = np.clip((quick - slow) / 12, 0, 1)
    return _apply(x, uniform_filter1d(start * attack + (1 - start) * body, 48))


def drive(x, amount=6.0, bias=0.0):
    """Warm saturation, four times oversampled. The peak stays where it was."""
    p = np.abs(x).max() + 1e-9
    y = signal.resample_poly(x / p, 4, 1, axis=0) * db(amount)
    y = np.tanh(y + bias) - np.tanh(bias)
    y = signal.resample_poly(y, 1, 4, axis=0)[: len(x)]
    return y / (np.abs(y).max() + 1e-9) * p


def true_peak(x):
    return float(np.abs(signal.resample_poly(x, 4, 1, axis=0)).max())


def shave(x, ceiling=-2.5, knee=0.5):
    """Rounds off the tips of short peaks instead of turning everything down: keeps blows dense and hard."""
    y, c = signal.resample_poly(x, 4, 1, axis=0), db(ceiling)
    k = c * knee
    y = np.where(np.abs(y) > k, np.sign(y) * (k + (c - k) * np.tanh((np.abs(y) - k) / (c - k))), y)
    return signal.resample_poly(y, 1, 4, axis=0)[: len(x)]


def limit(x, ceiling=-2.0, release=0.06):
    """Look-ahead limiter on four times oversampled peaks."""
    p = np.abs(signal.resample_poly(x, 4, 1, axis=0))
    p = p if p.ndim == 1 else p.max(1)
    p = p[: len(x) * 4].reshape(-1, 4).max(1)
    w = n_of(0.003)
    need = np.maximum(maximum_filter1d(p, 2 * w + 1, mode="nearest") / db(ceiling), 1.0)
    g = 1 / _follow(need, 0.0, np.exp(-1 / (release * SR)))
    g = np.minimum(uniform_filter1d(g, w, mode="nearest"), 1)
    return x * (g if x.ndim == 1 else g[:, None])


# --- loudness (ITU-R BS.1770) --------------------------------------------------------------------------


def weigh(x):
    """The signal as the ear weighs it."""
    y = signal.lfilter([1.53090959, -2.65116903, 1.16916686], [1, -1.66363794, 0.71259543], x, axis=0)
    return signal.lfilter([1, -2, 1], [1, -1.98916967, 0.98919416], y, axis=0)


def _windows(x, seconds, hop):
    y = weigh(x if x.ndim == 2 else x[:, None])
    n, h = n_of(seconds), n_of(hop)
    y = np.pad(y, ((n, n), (0, 0)))
    c = np.cumsum(np.vstack([np.zeros(y.shape[1]), y**2]), 0)
    i = np.arange(0, len(y) - n + 1, h)
    return ((c[i + n] - c[i]) / n).sum(1)


def momentary(x, seconds=0.4):
    """Loudness of the loudest 0.4 s, in LUFS."""
    return float(-0.691 + 10 * np.log10(_windows(x, seconds, 0.01).max() + 1e-12))


def loudness(x):
    """Integrated loudness in LUFS, with both gates."""
    z = _windows(x, 0.4, 0.1)[4:-4]
    lufs = lambda v: -0.691 + 10 * np.log10(v + 1e-12)
    z = z[lufs(z) > -70]
    if not len(z):
        return -99.0
    return float(lufs(z[lufs(z) > lufs(z.mean()) - 10].mean()))


# --- loops -----------------------------------------------------------------------------------------------


def wrap(x, seconds):
    """Folds what rings on after the end of a loop back onto its beginning."""
    n = n_of(seconds)
    out = np.zeros((n,) + x.shape[1:])
    for i in range(0, len(x), n):
        out[: len(x[i : i + n])] += x[i : i + n]
    return out


def around(x, treat, lead=3.0):
    """Treats a loop with something that has a memory (a filter, a compressor) as if it had been running for a while."""
    k = min(n_of(lead), len(x))
    return treat(np.concatenate([x[-k:], x, x[:k]]))[k : k + len(x)]


def seamless(x, seconds, over=2.0):
    """A loop out of a longer texture: its end crosses into its beginning at equal power."""
    n, k = n_of(seconds), n_of(over)
    assert len(x) >= n + k, "the texture is too short for this loop"
    w = np.linspace(0, np.pi / 2, k)
    w = w if x.ndim == 1 else w[:, None]
    out = np.array(x[:n])
    out[:k] = x[:k] * np.sin(w) + x[n : n + k] * np.cos(w)
    return out
