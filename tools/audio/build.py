# /// script
# requires-python = ">=3.13"
# dependencies = ["numba", "numpy", "scipy", "soundfile"]
# ///
"""Builds the sounds of the game:  uv run tools/audio/build.py [pattern of names]

Fetches the recordings of sources.tsv once (into $SOUND_WORK, else ~/.cache/arpg-sound), makes every sound, writes
assets/audio/*.ogg and assets/data/sounds.ron. Needs curl and an ffmpeg with libvorbis.
"""
import csv
import hashlib
import re
import subprocess
import sys
import zlib
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import drowned  # noqa: F401
import hits  # noqa: F401
import magic  # noqa: F401
import moves  # noqa: F401
import music  # noqa: F401
import places  # noqa: F401
import souls  # noqa: F401
import things  # noqa: F401
from dsp import *
from listing import SOUNDS

ROOT = Path(__file__).parents[2]
OUT, TABLE, LIST = ROOT / "assets/audio", ROOT / "assets/data/sounds.ron", Path(__file__).with_name("sources.tsv")
CEILING = -2.5  # dB, true peak before encoding


def fetch():
    """Brings what is missing and checks that it is what the sounds were made from."""
    SOURCES.mkdir(parents=True, exist_ok=True)

    def one(row):
        path = SOURCES / row["name"]
        if path.exists():
            return
        part = ["-r", row["part"]] if row["part"] else []  # one packed file out of a big archive
        new = path.with_name(path.name + ".part")
        subprocess.run(["curl", "-fsSL", "--retry", "8", "--retry-all-errors", "-o", str(new), *part, row["url"]], check=True)
        if part:
            new.write_bytes(zlib.decompress(new.read_bytes(), -15))
        if hashlib.sha256(new.read_bytes()).hexdigest() != row["sha256"]:
            raise SystemExit(f"{row['name']} is not the recording it was: {row['url']}")
        new.rename(path)

    with open(LIST) as f, ThreadPoolExecutor(8) as pool:
        list(pool.map(one, csv.DictReader(f, delimiter="\t")))


def render(name, n):
    """One variant: without rumble below 30 Hz, without silence at its ends."""
    s = SOUNDS[name]
    if s.turns:
        return around(s.make(n), lambda x: high(x, 30))
    x = high(s.make(n), 30)
    m = np.abs(x) if x.ndim == 1 else np.abs(x).max(1)
    first = 0 if s.soft else max(0, int(np.argmax(m > m.max() * db(-30))) - 20)
    last = len(m) - int(np.argmax(m[::-1] > m.max() * db(-58)))
    return fade(x[first:last], 0.004 if s.soft else 0.0004, 0.008 if s.soft else 0.03)


def level(variants, s):
    """Makes the variants equally loud, below the ceiling, and says how much the game turns them down."""
    if s.turns:
        measure, tame, push = loudness, lambda x, top: around(x, lambda y: limit(y, top)), 1.0
    elif len(variants[0]) > 5 * SR:
        measure, tame, push = loudness, limit, 1.0
    else:  # the sharper the peaks, the more of their tips may go
        measure, tame = momentary, shave
        push = float(np.clip(max(20 * np.log10(true_peak(x)) - measure(x) for x in variants) - 13, 0, 4))
    want = min(measure(x) - 20 * np.log10(true_peak(x)) + CEILING for x in variants) + push
    want = max(want, s.loud)
    out = []
    for x in variants:
        for _ in range(6):
            x = tame(x * db(want - measure(x)), CEILING)
        out.append(x)
    return out, min(1.0, float(db(s.loud - np.mean([measure(x) for x in out]))))


def plays_on(path):
    """Would the game's decoder (lewton) play a file beyond its stated end, so that a loop stumbles? It hands out a long
    block early when a short one follows; if the last page but one ends just there, it loses count."""
    data, i, new, long, done = path.read_bytes(), 0, True, [], []
    while i < len(data):  # page by page; every packet says in its first byte whether its block is long
        sizes = data[i + 27 : i + 27 + data[i + 26]]
        i += 27 + len(sizes)
        for size in sizes:
            if new:
                long.append(data[i] >> 1 & 1)
            i += size
            new = size < 255
        done.append(len(long) if new else len(long) - 1)
    return long[done[-2] - 1] > long[done[-2]]


def write(name, variants, folder):
    """Ogg Vorbis without any remarks inside, so that the same sound is the same file."""
    quality = "5" if variants[0].ndim == 1 else "2.5" if name.startswith("air_") else "3.5"
    for n, x in enumerate(variants, 1):
        path = folder / f"{name}_{n}.ogg"
        for page in (1000, 900, 800, 700):  # milliseconds of sound on one page of the file
            args = ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(SR), "-ac", str(1 if x.ndim == 1 else 2), "-i", "-"]
            args += ["-c:a", "libvorbis", "-q:a", quality, "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact"]
            subprocess.run([*args, "-page_duration", f"{page}000", str(path)], input=x.astype(np.float32).tobytes(), check=True)
            if not (SOUNDS[name].turns and plays_on(path)):
                break


def table(gains, old=""):
    """sounds.ron. What was not built now keeps its gain."""
    known = {k: float(v) for k, v in re.findall(r'"(\w+)": \(files: \d+, gain: ([\d.]+)', old)} | gains
    lines, group = ["// Every sound: how many variants there are and how the game plays them.", "// Written by `tools/audio/build.py`, never by hand.", "{"], None
    order = list(dict.fromkeys(s.group for s in SOUNDS.values()))
    for name, s in sorted(SOUNDS.items(), key=lambda e: order.index(e[1].group)):
        if s.group != group:
            lines += [*([""] if group else []), f"    // {s.group}"]
            group = s.group
        gain = f"{known.get(name, 0.5):.3f}".rstrip("0").ljust(3, "0")
        turns = ", turns: true" if s.turns else ""
        lines.append(f'    "{name}": (files: {s.files}, gain: {gain}, pitch: {float(s.pitch)}, reach: {float(s.reach)}, most: {s.most}, gap: {float(s.gap)}{turns}),')
    return "\n".join([*lines, "}", ""])


def make(names, folder, table_path):
    """Renders, levels and writes the named sounds; returns the finished signals."""
    folder.mkdir(parents=True, exist_ok=True)
    gains, done = {}, {}
    with ProcessPoolExecutor() as pool:
        jobs = {name: [pool.submit(render, name, n) for n in range(SOUNDS[name].files)] for name in names}
        for name in names:
            done[name], gains[name] = level([j.result() for j in jobs[name]], SOUNDS[name])
            write(name, done[name], folder)
            print(f"{name:16s} {len(done[name])} files, gain {gains[name]:.2f}", flush=True)
    table_path.write_text(table(gains, table_path.read_text() if table_path.exists() else ""))
    return done


if __name__ == "__main__":
    fetch()
    want = re.compile(sys.argv[1] if len(sys.argv) > 1 else ".*")
    make([name for name in SOUNDS if want.fullmatch(name)], OUT, TABLE)
