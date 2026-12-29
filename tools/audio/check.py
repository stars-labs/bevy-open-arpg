# /// script
# requires-python = ">=3.13"
# dependencies = ["numba", "numpy", "scipy", "soundfile"]
# ///
"""Measures the finished files:  uv run tools/audio/check.py

One line per sound: loudness as the game plays it, peak of the file, time until the attack is there, colour, share of the
energy in five bands, how alike the two most similar variants are. Ends with an error if something breaks a rule.
"""
import re
import sys
from concurrent.futures import ProcessPoolExecutor

import build
from dsp import *

LIMIT = 14_000_000  # bytes for everything
BANDS = (20, 80), (80, 250), (250, 1000), (1000, 4000), (4000, 20000)


def seam(x):
    """How sharp the bend from the end to the start is, against the sharpest hundredth of the bends around it. A loop that is cut hard gets 2 to 16."""
    bend = np.abs(np.diff(np.concatenate([x[-SR:], x[:SR]]), 2, axis=0))
    bend = bend.reshape(len(bend), -1).max(1)[: len(bend) // 16 * 16].reshape(-1, 16).max(1)
    here = len(bend) // 2
    return float(bend[here - 1 : here + 1].max() / np.percentile(bend, 99))


def alike(a, b):
    """The highest correlation of two variants, whatever their shift."""
    a, b = a / (np.linalg.norm(a) + 1e-9), b / (np.linalg.norm(b) + 1e-9)
    return float(np.abs(signal.fftconvolve(a, b[::-1])).max())


def measure(job):
    name, files, gain, turns = job
    paths = [build.OUT / f"{name}_{n}.ogg" for n in range(1, files + 1)]
    if name not in build.SOUNDS or not all(p.exists() for p in paths):
        return f"{name:16s} missing", [f"{name}: a file or its generator is missing"]
    s, bad, xs = build.SOUNDS[name], [], [sf.read(p)[0] for p in paths]
    long = turns or len(xs[0]) > 5 * SR
    louds = [(loudness if long else momentary)(x) + level(gain) for x in xs]
    peak = max(level(true_peak(x)) for x in xs)
    monos = [x if x.ndim == 1 else x.mean(1) for x in xs]
    rise = max(float(np.argmax(np.abs(m) > np.abs(m).max() * db(-12))) / SR * 1000 for m in monos)
    power = sum(np.abs(np.fft.rfft(m, 1 << 21))[: 1 << 20] ** 2 for m in monos)
    f = np.fft.rfftfreq(1 << 21, 1 / SR)[: 1 << 20]
    shares = [power[(f >= a) & (f < b)].sum() / power.sum() for a, b in BANDS]
    centre = float((f * power).sum() / power.sum())
    offset = max(abs(float(m.mean())) for m in monos)
    end = max(level(np.abs(m[-30:]).max() * gain) for m in monos)
    same = max((alike(a, b) for i, a in enumerate(monos) for b in monos[:i]), default=0.0)
    joint = max(seam(x) for x in xs) if turns else 0.0
    if abs(np.mean(louds) - s.loud) > 1:
        bad.append(f"should be at {s.loud} LUFS")
    if peak > -1.5:
        bad.append("peak above -1.5 dB")
    if offset > 0.005:
        bad.append("DC offset")
    if not turns and end > -50:
        bad.append("ends with a click")
    if same > 0.8:
        bad.append("two variants are the same")
    if joint > 1.5:
        bad.append("the loop has a seam")
    if turns and build.plays_on(paths[0]):
        bad.append("the game plays the loop beyond its end")
    text = f"{name:16s} {files} {len(xs[0]) / SR:6.1f} {np.mean(louds):6.1f} {peak:6.1f} {rise:6.1f} {centre:6.0f}  {' '.join(f'{v:.2f}' for v in shares)}  {same:.2f} {joint:5.2f}"
    return text, [f"{name}: {b}" for b in bad]


if __name__ == "__main__":
    table = build.TABLE.read_text()
    rows = re.findall(r'"(\w+)": \(files: (\d+), gain: ([\d.]+)[^)]*?(, turns: true)?\)', table)
    print("name             n   secs   LUFS   peak attack centre   <80 -250  -1k  -4k  >4k  alike seam")
    wrong = [f"{name}: not in the table" for name in build.SOUNDS if name not in {r[0] for r in rows}]
    with ProcessPoolExecutor() as pool:
        for text, bad in pool.map(measure, [(a, int(b), float(c), bool(d)) for a, b, c, d in rows]):
            print(text)
            wrong += bad
    files = list(build.OUT.iterdir())
    size = sum(p.stat().st_size for p in files)
    if len(files) != sum(int(r[1]) for r in rows):
        wrong.append("files and table do not match")
    if size > LIMIT:
        wrong.append("too big")
    print(f"{len(files)} files, {size / 1e6:.2f} MB")
    sys.exit("\n".join(wrong) if wrong else 0)
