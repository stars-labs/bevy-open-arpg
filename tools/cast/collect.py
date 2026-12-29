"""Collect clips of the Mesh2Motion library (CC0) in one file that Python can read.

    blender -b --factory-startup -P tools/cast/collect.py -- <library folder> <out.glb> [all]

`library folder` holds skeleton.glb and animations/ in packed form. Only the turns of the
bones and the way of the hips are kept. Without `all` only the clips that moves.py names.
"""

import sys
from pathlib import Path

import bpy

sys.path.insert(0, str(Path(__file__).parent))
from moves import MOVES  # noqa: E402

library, out, *everything = sys.argv[sys.argv.index("--") + 1 :]
library = Path(library)
NAMES = sorted(p.stem for p in (library / "animations").glob("*.glb")) if everything else sorted({key.clip for move in MOVES.values() for key in move.keys})
SIDES = ("clavicle", "upperarm", "lowerarm", "hand", "thigh", "calf", "foot", "ball")
KEEP = {"root", "pelvis", "spine_01", "spine_02", "spine_03", "neck_01", "head"} | {f"{n}_{s}" for s in "lr" for n in SIDES}

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=str(library / "skeleton.glb"))
arm = next(o for o in bpy.data.objects if o.type == "ARMATURE")
arm.name = "Armature"
for o in [o for o in bpy.data.objects if o != arm]:
    bpy.data.objects.remove(o)
bpy.context.view_layer.objects.active = arm
arm.select_set(True)
bpy.ops.object.mode_set(mode="EDIT")
for b in list(arm.data.edit_bones):
    if b.name not in KEEP:
        arm.data.edit_bones.remove(b)
bpy.ops.object.mode_set(mode="OBJECT")
arm.animation_data_create()

for name in NAMES:
    before = set(bpy.data.actions), set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(library / "animations" / f"{name}.glb"))
    action = next(iter(set(bpy.data.actions) - before[0]))
    for o in set(bpy.data.objects) - before[1]:
        bpy.data.objects.remove(o)
    for layer in action.layers:
        for strip in layer.strips:
            for bag in strip.channelbags:
                for curve in list(bag.fcurves):
                    bone = curve.data_path.split('"')[1] if '"' in curve.data_path else ""
                    part = curve.data_path.rsplit(".", 1)[-1]
                    if bone not in KEEP or part == "scale" or (part == "location" and bone not in ("pelvis", "root")):
                        bag.fcurves.remove(curve)
    action.name = name
    track = arm.animation_data.nla_tracks.new()
    track.name = name
    strip = track.strips.new(name, int(action.frame_range[0]), action)
    strip.name = name
    track.mute = True
    if action.slots:
        strip.action_slot = action.slots[0]

bpy.ops.export_scene.gltf(filepath=out, export_animation_mode="NLA_TRACKS", export_yup=True, export_optimize_animation_size=False, export_def_bones=False, export_force_sampling=True)
print("CLIPS", len(NAMES))
