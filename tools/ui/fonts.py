#!/usr/bin/env python3
"""The letters of the interface: Latin and Chinese glyphs in one file per use.

    python3 tools/ui/fonts.py <work dir> [out dir]      writes {text,strong,title}.ttf, into assets/fonts by default

A line of Chinese text holds figures and names of keys, so both come from one file with one
baseline and one height. Latin letters are enlarged a little to stand beside the Chinese
ones; figures are the lining ones of equal width. `text` has every character the game uses
and the 3755 common ones (first level of GB 2312), the other two only what the game uses.
The sources are fetched into the work dir. Needs fonttools.
"""

import re
import sys
import urllib.request
from pathlib import Path

from fontTools import subset
from fontTools.merge import Merger
from fontTools.ttLib import TTFont
from fontTools.ttLib.scaleUpem import scale_upem
from fontTools.varLib import instancer

ROOT = Path(__file__).resolve().parents[2]
SHELF = "https://raw.githubusercontent.com/google/fonts/main/ofl/"
SOURCES = {
    "NotoSerifSC": "notoserifsc/NotoSerifSC%5Bwght%5D.ttf",
    "CrimsonPro": "crimsonpro/CrimsonPro%5Bwght%5D.ttf",
    "Cinzel": "cinzel/Cinzel%5Bwght%5D.ttf",
}
LICENCES = {"NotoSerifSC": "notoserifsc/OFL.txt", "CrimsonPro": "crimsonpro/OFL.txt", "Cinzel": "cinzel/OFL.txt"}
# file: (Latin face, its weight, how much larger, weight of the Chinese, all common characters)
FILES = {
    "text": ("CrimsonPro", 480, 1.16, 500, True),
    "strong": ("CrimsonPro", 700, 1.16, 800, False),
    "title": ("Cinzel", 640, 1.02, 800, False),
}
# Height above and depth below the baseline: Chinese signs and figures sit in the middle of a line.
RISE, FALL = 960, -240
MORE = "“”‘’「」『』《》〈〉【】—–…·，。、；：？！（）％＋－×÷／～№→←↑↓•°"


def fetch(folder):
    folder.mkdir(parents=True, exist_ok=True)
    for name, path in [*((f"{n}.ttf", p) for n, p in SOURCES.items()), *((f"{n}-OFL.txt", p) for n, p in LICENCES.items())]:
        if not (folder / name).exists():
            ask = urllib.request.Request(SHELF + path, headers={"User-Agent": "Mozilla/5.0"})
            (folder / name).write_bytes(urllib.request.urlopen(ask, timeout=300).read())


def used():
    """Every character that stands in a text of the game."""
    files = [*ROOT.glob("src/**/*.rs"), *ROOT.glob("assets/data/*.ron")]
    return {c for f in files for c in f.read_text() if ord(c) > 126}


def common():
    return {bytes((row + 160, cell + 160)).decode("gb2312") for row in range(16, 56) for cell in range(1, 95) if not (row == 55 and cell > 89)}


def latin(path, weight, grow, letters):
    font = instancer.instantiateVariableFont(TTFont(path), {"wght": weight})
    own = font["cmap"].getBestCmap()
    figures(font)
    keep = subset.Options(layout_features=["kern", "liga", "mark", "mkmk", "ccmp"], hinting=False, notdef_outline=True, name_IDs=[1, 2], drop_tables=["DSIG", "GDEF"])
    cut = subset.Subsetter(keep)
    cut.populate(unicodes=[c for c in own if c < 0x250 or chr(c) in letters])
    cut.subset(font)
    scale_upem(font, round(1000 * grow))
    font["head"].unitsPerEm = 1000
    return font


def figures(font):
    """Lining figures of equal width become the usual ones."""
    names = {font.getBestCmap()[c]: c for c in range(48, 58)}
    swap = {n: n for n in names}
    table = font["GSUB"].table if "GSUB" in font else None
    for tag in ("lnum", "tnum"):
        for record in table.FeatureList.FeatureRecord if table else []:
            if record.FeatureTag != tag:
                continue
            for i in record.Feature.LookupListIndex:
                for part in table.LookupList.Lookup[i].SubTable:
                    part = getattr(part, "ExtSubTable", part)
                    if hasattr(part, "mapping"):
                        swap = {n: part.mapping.get(g, g) for n, g in swap.items()}
    for sub in font["cmap"].tables:
        for name, code in names.items():
            if code in sub.cmap:
                sub.cmap[code] = swap[name]
    wide = {font["hmtx"][g][0] for g in swap.values()}
    print("  figures:", "equal" if len(wide) == 1 else f"widths {sorted(wide)}", list(swap.values())[:3])


def chinese(path, weight, letters, have):
    font = instancer.instantiateVariableFont(TTFont(path), {"wght": weight})
    keep = subset.Options(layout_features=[], hinting=False, notdef_outline=True, name_IDs=[1, 2], drop_tables=["DSIG", "GDEF", "GPOS", "GSUB", "vhea", "vmtx", "VORG", "BASE", "STAT"])
    cut = subset.Subsetter(keep)
    cut.populate(unicodes=[ord(c) for c in letters if ord(c) not in have])
    cut.subset(font)
    if font["head"].unitsPerEm != 1000:
        scale_upem(font, 1000)
    return font


def main():
    work = Path(sys.argv[1])
    fetch(work)
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "assets/fonts"
    out.mkdir(parents=True, exist_ok=True)
    need = used() | set(MORE)
    for name, (face, weight, grow, heavy, every) in FILES.items():
        letters = need | (common() if every else set())
        west = latin(work / f"{face}.ttf", weight, grow, letters)
        for sub in west["cmap"].tables:  # these stand as wide as a Chinese sign
            for code in (0xB7, 0x2014, 0x2026):
                sub.cmap.pop(code, None)
        east = chinese(work / "NotoSerifSC.ttf", heavy, letters, set(west.getBestCmap()))
        parts = []
        for i, font in enumerate((west, east)):
            for table in ("post", "OS/2", "gasp", "STAT", "avar", "MVAR", "HVAR"):
                if table in font and table not in ("post", "OS/2"):
                    del font[table]
            path = work / f"{name}_{i}.ttf"
            font.save(path)
            parts.append(str(path))
        font = Merger().merge(parts)
        for table in ("hhea",):
            font[table].ascent, font[table].descent, font[table].lineGap = RISE, FALL, 0
        os2 = font["OS/2"]
        os2.sTypoAscender, os2.sTypoDescender, os2.sTypoLineGap, os2.usWinAscent, os2.usWinDescent = RISE, FALL, 0, RISE, -FALL
        os2.usWeightClass, os2.fsSelection = 400, 0x40 | 0x80
        family = f"Reliquary {name.title()}"
        font["name"].names = []
        for i, text in ((0, "Glyphs of " + face + " and Noto Serif SC, SIL Open Font License 1.1"), (1, family), (2, "Regular"), (3, family), (4, family), (5, "Version 1.0"), (6, family.replace(" ", ""))):
            font["name"].setName(text, i, 3, 1, 0x409)
        font.save(out / f"{name}.ttf")
        got = set(font.getBestCmap())
        print(f"{name}.ttf: {len(font.getGlyphOrder())} glyphs, {(out / f'{name}.ttf').stat().st_size // 1024} KB, missing: {''.join(sorted(c for c in letters if ord(c) not in got))}")
    for name in LICENCES:
        (out / f"{name}-OFL.txt").write_bytes((work / f"{name}-OFL.txt").read_bytes())


if __name__ == "__main__":
    main()
