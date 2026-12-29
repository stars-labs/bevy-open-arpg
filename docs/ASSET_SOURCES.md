# Where the assets come from

Every folder of `assets/`, the program that writes it and the material it starts from.
Generated files are never edited by hand: change the program and run it again.

| Folder | Written by | Starts from |
| --- | --- | --- |
| `textures/` | `tools/textures/surfaces.py` | Poly Haven scans, CC0 (list below) |
| `models/` | `tools/blender/kit/build.py` | own forms; rocks, roots and trunks from Poly Haven scans, CC0 (`tools/blender/kit/scans.py`) |
| `figures/` | `tools/cast/` (`rig.py`, `finish.py`, `pack.py`; moves: `clips.py`, `moves.py`) | own pictures made with FLUX.2 klein (Apache-2.0), turned into models with TRELLIS.2 (MIT) and fitted to a skeleton here; skeleton and moves from Mesh2Motion, CC0 |
| `maps/` | `tools/world/reliquary.py` | own design |
| `shaders/` | by hand | own |
| `data/` | by hand | own |
| `fonts/` | `tools/ui/fonts.py` | Cinzel, Crimson Pro and Noto Serif SC, SIL Open Font License (texts beside the files), cut to the characters the game writes and put together |
| `images/ui/` | `tools/ui/` | `frames`, `things`: own forms, modelled and lit in Blender (`forge.py`, `studio.py`, `frames.py`, `things.py`, `pack.py`), the things from the pieces of `models/`; `chart_*`: drawn from the plans in `maps/` (`chart.py`); `skills`, `signs`, `face_*`, `hero_*`, `leaf`, `sheet`, `title`, `dawn`: own pictures made with FLUX.2 klein (Apache-2.0) and other generative models for this game (`paint.py`, `icons.py`, `pictures.py`) |
| `audio/` | `tools/audio/generate_sfx.py` | own synthesis |

## Poly Haven surfaces (CC0, polyhaven.com)

`burned_ground_01`, `rocky_trail`, `stone_pathway_02`, `monastery_stone_floor`, `cobblestone_floor_08`,
`rocks_ground_01`, `brown_mud`, `coast_sand_rocks_02`, `rock_face_04`, `rock_2`, `rock_wall_08`,
`weathered_brown_planks`, `roof_slates_02`, `rusty_metal_04`, `pine_bark`, `withered_grass`

## Poly Haven models (CC0), used for their forms only

`boulder_01`, `namaqualand_boulder_02` to `_05`, `rock_07`, `rock_09`, `namaqualand_cliff_01`, `namaqualand_cliff_02`,
`coastal_cliff_01`, `tree_stump_01`, `tree_stump_02`, `dead_tree_trunk`, `dead_tree_trunk_02`, `root_cluster_01`, `root_cluster_02`
