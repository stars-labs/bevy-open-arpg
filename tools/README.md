# Programs that make the assets

Nothing in `assets/` that comes from here is edited by hand: change the program, run it, look at the sheet it
writes, copy the result into `assets/` and commit both together. What everything starts from and under which
licence stands in [docs/ASSET_SOURCES.md](../docs/ASSET_SOURCES.md).

| What | Command | Then |
| --- | --- | --- |
| Pieces of buildings, nature, weapons, things | `blender -b --factory-startup -P tools/blender/kit/build.py -- out/kit [piece ...]` | `kit.forms`, `kit.ron` to `assets/models/`, then build the maps again: they contain the ground plans of the pieces |
| Maps | `python3 tools/world/<name>.py out/maps` | `<name>.map` to `assets/maps/`; `<name>.jpg` is the plan |
| Surfaces | `python3 tools/textures/surfaces.py <cache> out/textures` | to `assets/textures/` |
| Pictures for the web | `python3 tools/textures/small.py [name ...]` after a picture of a figure or a surface has changed | writes `assets/small/` itself |
| Figures | picture (`tools/cast/pictures.tsv`), model (TRELLIS.2), `rig.py` with the options in `tools/cast/figures.tsv`, `pack.py figure` | `.fig` and three pictures to `assets/figures/` |
| Cloaks | `python3 tools/cast/cloaks.py <cloth.png> <out> <name>` | to `assets/figures/`; the cut is `<name>.cloak` |
| Moves | `collect.py` once, then `python3 tools/cast/pack.py moves <collected.glb> moves.bin` | to `assets/figures/`; the moves are put together in `tools/cast/moves.py` |
| Sounds and music | `uv run tools/audio/build.py [pattern]`, checked by `tools/audio/check.py` | writes `assets/audio/` and `assets/data/sounds.ron` itself |

A new piece of the kit is a Python function with `@piece(...)`; the names a rule file or a map uses are checked by
the tests. Pieces are looked at from the game's camera (`sheet.jpg`), not from the front.
