"""Turn a generated figure (A-pose, textured) into a game model on the shared skeleton.

    blender -b --factory-startup -P tools/cast/rig.py -- in.glb out_folder name [--sheet front.png]
        [--height 1.85] [--faces 12000] [--size 1024] [--glow] [--hands closed|loose|open]
        [--dye 240-320:0.5:1.3] [--python python3] [--work dir]

Writes into out_folder:
    name.glb      skinned mesh in the skeleton's rest pose, no materials
    name_c.jpg    colour
    name_n.jpg    normal x, normal y (OpenGL), glow
    name_s.jpg    openness (occlusion), roughness, metal

The fine model is measured from its front view (landmarks.py), a lighter copy with a fresh
layout takes over its surface, and weights come from distances through the solid body
(weights.py). All figures share bone axes and hip height, so one set of moves (moves.py)
fits everyone; only the lengths of the bones differ. The skeleton is the CC0 one of
Mesh2Motion. pictures.tsv tells how the pictures were made that the models come from.
"""

import argparse
import json
import math
import random
import subprocess
import sys
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).parent
BONES = ["pelvis", "spine_01", "spine_02", "spine_03", "neck_01", "head"] + [
    f"{n}_{s}" for s in "lr" for n in ("clavicle", "upperarm", "lowerarm", "hand", "thigh", "calf", "foot", "ball")
]
FRONT = 1536  # pixels of the front view

ap = argparse.ArgumentParser()
ap.add_argument("source")
ap.add_argument("out", type=Path)
ap.add_argument("name")
ap.add_argument("--sheet")
ap.add_argument("--height", type=float, default=1.85)
ap.add_argument("--faces", type=int, default=12000)
ap.add_argument("--size", type=int, default=1024)
ap.add_argument("--glow", action="store_true", help="bright orange, green or blue spots of the picture shine")
ap.add_argument("--dye", help="LOW-HIGH:VALUE:SATURATION, see finish.py")
ap.add_argument("--hands", choices=("closed", "loose", "open"), default="closed", help="closed: around the handle of a weapon")
ap.add_argument("--python", default="python3", help="an interpreter with numpy, scipy, opencv and rtmlib")
ap.add_argument("--skeleton", required=True, help="skeleton.glb of Mesh2Motion")
ap.add_argument("--work", type=Path, default=Path("/tmp/rig"))
a = ap.parse_args(sys.argv[sys.argv.index("--") + 1 :])
a.work.mkdir(parents=True, exist_ok=True)
a.out.mkdir(parents=True, exist_ok=True)
unit = a.height / 1.75


def helper(script, *args):
    subprocess.run([a.python, HERE / script, *map(str, args)], check=True, env={"PATH": "/usr/bin:/bin", "HOME": str(Path.home()), "SSL_CERT_FILE": "/etc/ssl/certs/ca-bundle.crt"})


def only(*objects):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objects[-1]


# ---- the fine model, standing on the floor, `height` tall

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
bpy.ops.import_scene.gltf(filepath=a.source)
parts = [o for o in scene.objects if o.type == "MESH"]
only(*parts)
if len(parts) > 1:
    bpy.ops.object.join()
fine = bpy.context.view_layer.objects.active
bpy.ops.object.parent_clear(type="CLEAR_KEEP_TRANSFORM")
only(fine)
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
for o in list(scene.objects):
    if o != fine:
        bpy.data.objects.remove(o)


def points(mesh):
    co = np.empty(len(mesh.vertices) * 3, np.float32)
    mesh.vertices.foreach_get("co", co)
    return co.reshape(-1, 3).astype(np.float64)


def move(mesh, co):
    mesh.vertices.foreach_set("co", co.astype(np.float32).ravel())
    mesh.update()


co = points(fine.data)
lo, hi = co.min(0), co.max(0)
move(fine.data, (co - [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, lo[2]]) * a.height / (hi[2] - lo[2]))
fine.data.shade_smooth()


# ---- its pictures

nodes = fine.data.materials[0].node_tree.nodes
shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")


def source(socket):
    """The picture behind an input of the generated material, and the channel of it that is used."""
    links = shader.inputs[socket].links
    channel = None
    while links:
        node = links[0].from_node
        if node.type == "TEX_IMAGE":
            return node.image, channel
        if node.type == "SEPARATE_COLOR":
            channel = "RGB".index(links[0].from_socket.name[0])
        links = next((i.links for i in node.inputs if i.links), None)
    return None, None


skin, _ = source("Base Color")
rough_of, rough_at = source("Roughness")
metal_of, metal_at = source("Metallic")
bumps, _ = source("Normal")
print("PICTURES", skin.size[:], rough_of and rough_at, metal_of and metal_at, bool(bumps))


def painted(mesh, build):
    """A material that shows exactly what `build` returns, without light."""
    m = bpy.data.materials.new("plain")
    m.use_nodes = True
    tree = m.node_tree
    tree.nodes.clear()
    out, emit = tree.nodes.new("ShaderNodeOutputMaterial"), tree.nodes.new("ShaderNodeEmission")
    tree.links.new(emit.outputs[0], out.inputs[0])
    tree.links.new(build(tree), emit.inputs[0])
    mesh.materials.clear()
    mesh.materials.append(m)
    return tree


def picture(tree, image, at=None, **settings):
    node = tree.nodes.new("ShaderNodeTexImage")
    node.image = image
    for key, value in settings.items():
        setattr(node, key, value)
    if at:
        tree.links.new(at, node.inputs[0])
    return node


S = a.height * 1.12
camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
scene.collection.objects.link(camera)
scene.camera = camera
camera.data.type = "ORTHO"
camera.data.ortho_scale = S
camera.location = (0, -10, a.height / 2)
camera.rotation_euler = (math.pi / 2, 0, 0)
scene.world = bpy.data.worlds.new("world")
scene.world.use_nodes = True
scene.world.node_tree.nodes["Background"].inputs[0].default_value = (1, 0, 1, 1)
scene.render.engine = "CYCLES"
scene.cycles.device = "CPU"
scene.cycles.use_denoising = False
scene.cycles.max_bounces = 0


def shoot(path, exr=False):
    scene.cycles.samples = 1 if exr else 8
    scene.cycles.pixel_filter_type = "BOX" if exr else "BLACKMAN_HARRIS"
    scene.cycles.filter_width = 0.01 if exr else 1.5
    scene.render.resolution_x = scene.render.resolution_y = FRONT
    scene.view_settings.view_transform = "Raw" if exr else "Standard"
    scene.render.image_settings.file_format = "OPEN_EXR" if exr else "PNG"
    scene.render.image_settings.color_mode = "RGB"
    if exr:
        scene.render.image_settings.color_depth = "32"
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


painted(fine.data, lambda tree: picture(tree, skin).outputs[0])
front = a.work / "front.png"
shoot(front)

if a.sheet:
    # The drawing is sharper than the generated surface: lay it over what faces the front.
    painted(fine.data, lambda tree: tree.nodes.new("ShaderNodeNewGeometry").outputs["Position"])
    shoot(a.work / "front_pos.exr", exr=True)
    helper("paint.py", front, a.sheet, a.work / "aligned.png", a.work / "colour.json")
    matrix = np.array(json.loads((a.work / "colour.json").read_text()), np.float32)
    px = np.empty(len(skin.pixels), np.float32)
    skin.pixels.foreach_get(px)
    px = px.reshape(-1, 4)
    linear = np.maximum(px[:, :3], 0) ** 2.2
    px[:, :3] = np.clip(linear @ matrix[:3] + matrix[3], 0, 1) ** (1 / 2.2)
    skin.pixels.foreach_set(px.ravel())
    skin.update()
    drawing = bpy.data.images.load(str(a.work / "aligned.png"))
    drawing.alpha_mode = "CHANNEL_PACKED"
    depth_of = bpy.data.images.load(str(a.work / "front_pos.exr"))
    depth_of.colorspace_settings.name = "Non-Color"

    def blended(tree):
        link = tree.links.new

        def node(kind, **settings):
            n = tree.nodes.new(kind)
            for key, value in settings.items():
                setattr(n, key, value)
            return n

        geo, place, at, facing = node("ShaderNodeNewGeometry"), node("ShaderNodeSeparateXYZ"), node("ShaderNodeCombineXYZ"), node("ShaderNodeSeparateXYZ")
        link(geo.outputs["Position"], place.inputs[0])
        link(geo.outputs["Normal"], facing.inputs[0])
        for i, (axis, middle) in enumerate(((0, 0.0), (2, a.height / 2))):
            r = node("ShaderNodeMapRange", clamp=False)
            r.inputs["From Min"].default_value, r.inputs["From Max"].default_value = middle - S / 2, middle + S / 2
            link(place.outputs[axis], r.inputs["Value"])
            link(r.outputs[0], at.inputs[i])
        paint = picture(tree, drawing, at.outputs[0], interpolation="Cubic")
        depth = picture(tree, depth_of, at.outputs[0], interpolation="Closest")
        own = picture(tree, skin)
        first = node("ShaderNodeSeparateXYZ")
        link(depth.outputs[0], first.inputs[0])
        gap = node("ShaderNodeMath", operation="SUBTRACT")
        link(place.outputs[1], gap.inputs[0])
        link(first.outputs[1], gap.inputs[1])
        seen = node("ShaderNodeMapRange")
        for key, value in {"From Min": 0.012 * a.height, "From Max": 0.02 * a.height, "To Min": 1, "To Max": 0}.items():
            seen.inputs[key].default_value = value
        link(gap.outputs[0], seen.inputs["Value"])
        face = node("ShaderNodeMapRange")
        face.inputs["From Min"].default_value, face.inputs["From Max"].default_value = -0.30, -0.62
        link(facing.outputs[1], face.inputs["Value"])
        both, share, mix = node("ShaderNodeMath", operation="MULTIPLY"), node("ShaderNodeMath", operation="MULTIPLY"), node("ShaderNodeMix", data_type="RGBA")
        link(seen.outputs[0], both.inputs[0])
        link(face.outputs[0], both.inputs[1])
        link(both.outputs[0], share.inputs[0])
        link(paint.outputs[1], share.inputs[1])
        link(share.outputs[0], mix.inputs[0])
        link(own.outputs[0], mix.inputs[6])
        link(paint.outputs[0], mix.inputs[7])
        return mix.outputs[2]

    colours = blended
else:
    colours = lambda tree: picture(tree, skin).outputs[0]


# ---- a lighter copy: nothing nobody can see, fewer faces, fresh layout

light = fine.copy()
light.data = fine.data.copy()
scene.collection.objects.link(light)
mesh = light.data
tree = BVHTree.FromPolygons([v.co for v in mesh.vertices], [p.vertices for p in mesh.polygons])
views = []
for i in range(60):
    z, t = 1 - 2 * (i + 0.5) / 60, i * 2.39996
    if z > -0.45:
        r = math.sqrt(1 - z * z)
        views.append(Vector((math.cos(t) * r, math.sin(t) * r, z)))
hidden = [
    p.index
    for p in mesh.polygons
    if not any(d.dot(p.normal) > 0.05 and tree.ray_cast(p.center + p.normal * 1e-4, d)[0] is None for d in views)
]
if len(hidden) < 0.7 * len(mesh.polygons):
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bm.faces.ensure_lookup_table()
    bmesh.ops.delete(bm, geom=[bm.faces[i] for i in hidden], context="FACES")
    # The generated model is split along its layout: sew it up, so that thinning keeps it whole.
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4 * unit)
    bm.to_mesh(mesh)
    bm.free()
print("HIDDEN", len(hidden), "left", len(mesh.polygons))
only(light)
if len(mesh.polygons) > a.faces:
    thin = light.modifiers.new("thin", "DECIMATE")
    thin.ratio = a.faces / len(mesh.polygons)
    bpy.ops.object.modifier_apply(modifier="thin")
mesh = light.data
mesh.shade_smooth()
while mesh.uv_layers:
    mesh.uv_layers.remove(mesh.uv_layers[0])
mesh.uv_layers.new(name="layout")
bpy.ops.object.mode_set(mode="EDIT")
bpy.ops.mesh.select_all(action="SELECT")
bpy.ops.uv.smart_project(angle_limit=math.radians(62), island_margin=0.003, area_weight=0.2, correct_aspect=True, scale_to_bounds=False)
bpy.ops.uv.select_all(action="SELECT")
bpy.ops.uv.average_islands_scale()
bpy.ops.uv.pack_islands(margin=0.004, rotate=True)
bpy.ops.object.mode_set(mode="OBJECT")


# ---- the surface moves over

BAKE = a.size * 2


def bake(kind, build, samples, name):
    target = bpy.data.images.new(name, BAKE, BAKE, alpha=False, float_buffer=False, is_data=kind == "NORMAL" or name == "stuff")
    if build:
        painted(fine.data, build)
    tree = painted(light.data, lambda t: t.nodes.new("ShaderNodeRGB").outputs[0])
    node = picture(tree, target)
    tree.nodes.active = node
    only(fine, light)
    scene.cycles.samples = samples
    settings = scene.render.bake
    settings.use_selected_to_active = True
    settings.cage_extrusion = 0.012 * unit
    settings.max_ray_distance = 0.035 * unit
    settings.margin = 10
    if kind == "NORMAL":
        settings.normal_space = "TANGENT"
    bpy.ops.object.bake(type=kind, use_clear=True)
    px = np.empty(BAKE * BAKE * 4, np.float32)
    target.pixels.foreach_get(px)
    return px.reshape(BAKE, BAKE, 4)[::-1, :, :3]


def with_bumps(tree_of):
    """The generated material itself, for the normals."""
    m = bpy.data.materials.new("bumps")
    m.use_nodes = True
    tree = m.node_tree
    if bumps:
        node = tree.nodes.new("ShaderNodeNormalMap")
        tree.links.new(picture(tree, bumps).outputs[0], node.inputs["Color"])
        tree.links.new(node.outputs[0], next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Normal"])
    tree_of.materials.clear()
    tree_of.materials.append(m)


def stuff(tree):
    """Openness, roughness, metal."""
    near = tree.nodes.new("ShaderNodeAmbientOcclusion")
    near.samples = 16
    near.inputs["Distance"].default_value = 0.16 * unit
    out = tree.nodes.new("ShaderNodeCombineColor")
    tree.links.new(near.outputs["AO"], out.inputs[0])
    for i, (image, channel, plain) in enumerate(((rough_of, rough_at, 0.7), (metal_of, metal_at, 0.0))):
        if image is None:
            out.inputs[i + 1].default_value = plain
            continue
        split = tree.nodes.new("ShaderNodeSeparateColor")
        tree.links.new(picture(tree, image).outputs[0], split.inputs[0])
        tree.links.new(split.outputs[channel or 0], out.inputs[i + 1])
    return out.outputs[0]


colour_px = bake("EMIT", colours, 4, "colour")
stuff_px = bake("EMIT", stuff, 6, "stuff")
with_bumps(fine.data)
normal_px = bake("NORMAL", None, 4, "normal")
np.savez(a.work / "baked.npz", colour=(colour_px * 255 + 0.5).astype(np.uint8), stuff=(stuff_px * 255 + 0.5).astype(np.uint8), normal=(normal_px * 255 + 0.5).astype(np.uint8))
helper("finish.py", a.work / "baked.npz", a.out / a.name, a.size, int(a.glow), *([a.dye] if a.dye else []))
mesh.materials.clear()


# ---- joints from the front view

helper("landmarks.py", front, a.work / "marks.json")
marks = np.array(json.loads((a.work / "marks.json").read_text())["kp"])
co = points(mesh)
tree = BVHTree.FromPolygons([Vector(v) for v in co], [p.vertices for p in mesh.polygons])
spot = lambda i: np.array([(marks[i][0] / FRONT - 0.5) * S, a.height / 2 - (marks[i][1] / FRONT - 0.5) * S])


def joint(p, thick):
    """Middle of the body behind that point of the front view, without cloth hanging behind it."""
    x, z = float(p[0]), float(p[1])
    ys = []
    for dx, dz in ((0, 0), (0.015, 0), (-0.015, 0), (0, 0.015), (0, -0.015)):
        q = (x + dx * unit, z + dz * unit)
        near = tree.ray_cast(Vector((q[0], -5, q[1])), Vector((0, 1, 0)))[0]
        far = tree.ray_cast(Vector((q[0], 5, q[1])), Vector((0, -1, 0)))[0]
        if near and far:
            ys.append(near.y + min(far.y - near.y, thick * unit) / 2)
    return np.array([x, float(np.median(ys)) if ys else 0.0, z])


J = {}
for s, shoulder, elbow, wrist, hip, knee, ankle, toe, knuckle in (("l", 5, 7, 9, 11, 13, 15, 17, 100), ("r", 6, 8, 10, 12, 14, 16, 20, 121)):
    J["upperarm_" + s], J["lowerarm_" + s] = joint(spot(shoulder), 0.16), joint(spot(elbow), 0.14)
    J["hand_" + s], J["knuckle_" + s] = joint(spot(wrist), 0.10), joint(spot(knuckle), 0.06)
    J["thigh_" + s], J["calf_" + s] = joint(spot(hip), 0.22), joint(spot(knee), 0.16)
    foot = J["foot_" + s] = joint(spot(ankle), 0.14)
    tip = spot(toe)
    ahead = tree.ray_cast(Vector((float(tip[0]), -5, 0.035 * unit)), Vector((0, 1, 0)))[0]
    y = ahead.y if ahead else foot[1] - 0.16 * unit
    J["ball_" + s] = np.array([foot[0] + (tip[0] - foot[0]) * 0.6, foot[1] + (y - foot[1]) * 0.62, 0.02 * unit])
    J["tip_" + s] = np.array([tip[0], y, 0.02 * unit])
middle = lambda n: (J[n + "_l"] + J[n + "_r"]) / 2
for n in ("thigh", "calf", "foot", "upperarm"):  # differences in depth between the sides are noise
    J[n + "_l"][1] = J[n + "_r"][1] = middle(n)[1]

bpy.ops.import_scene.gltf(filepath=a.skeleton)
src = next(o for o in scene.objects if o.type == "ARMATURE")
for o in [o for o in scene.objects if o.type == "MESH" and o not in (fine, light)]:
    bpy.data.objects.remove(o)
REST = {b.name: np.array(src.matrix_world @ b.head_local) for b in src.data.bones}
PARENT = {b.name: b.parent.name for b in src.data.bones if b.parent and b.name in BONES}
hips, shoulders = middle("thigh"), middle("upperarm")
hips[0] = shoulders[0] = 0
J["pelvis"] = hips + [0, 0.03 * unit, -0.015 * unit]
base, rise = J["pelvis"], shoulders[2] + 0.01 * unit - J["pelvis"][2]
for n in ("spine_01", "spine_02", "spine_03", "neck_01"):
    f = (REST[n][2] - REST["pelvis"][2]) / (REST["neck_01"][2] - REST["pelvis"][2])
    J[n] = np.array([0, base[1] + (REST[n][1] - REST["pelvis"][1]) * unit, base[2] + rise * f])
J["head"] = np.array([0, J["neck_01"][1] - 0.045 * unit, max(spot(31)[1] + 0.015 * unit, J["neck_01"][2] + 0.04 * unit)])
J["crown"] = np.array([0, J["head"][1], a.height])
for s, q in (("l", 1), ("r", -1)):
    J["clavicle_" + s] = np.array([q * 0.02 * unit, J["upperarm_" + s][1] - 0.02 * unit, J["upperarm_" + s][2] - 0.01 * unit])
AIM = {"pelvis": "spine_01", "spine_01": "spine_02", "spine_02": "spine_03", "spine_03": "neck_01", "neck_01": "head", "head": "crown"}
for s in "lr":
    AIM |= {f"{n}_{s}": f"{m}_{s}" for n, m in (("clavicle", "upperarm"), ("upperarm", "lowerarm"), ("lowerarm", "hand"), ("hand", "knuckle"), ("thigh", "calf"), ("calf", "foot"), ("foot", "ball"), ("ball", "tip"))}


# ---- weights on a copy that is whole across the seams

_, first, back = np.unique(np.round(co / (2e-4 * unit)).astype(np.int64), axis=0, return_index=True, return_inverse=True)
back = back.ravel()
mesh.calc_loop_triangles()
tri = np.empty(len(mesh.loop_triangles) * 3, np.int32)
mesh.loop_triangles.foreach_get("vertices", tri)
tri = back[tri.reshape(-1, 3)]
tri = tri[(tri[:, 0] != tri[:, 1]) & (tri[:, 1] != tri[:, 2]) & (tri[:, 0] != tri[:, 2])]
job = a.work / "skin.npz"
np.savez(job, v=co[first], f=tri, a=np.array([J[n] for n in BONES]), b=np.array([J[AIM[n]] for n in BONES]), voxel=0.011 * unit, power=4.0, smooth=3, cap=BONES.index("head"), cap_z=J["head"][2])
helper("weights.py", job, a.work / "weights.npz")
W = np.load(a.work / "weights.npz")["w"][back]
keep = np.argsort(-W, 1)[:, :4]
Z = np.zeros_like(W)
np.put_along_axis(Z, keep, np.take_along_axis(W, keep, 1), 1)
W = Z / Z.sum(1, keepdims=True)


# ---- into the rest pose of the skeleton

arc = lambda p, q: np.array(Vector(p).normalized().rotation_difference(Vector(q).normalized()).to_matrix())
towards = {n: REST[AIM[n]] - REST[n] for n in BONES if AIM[n] in REST} | {"head": np.array([0, 0, 1.0])}
for s, q in (("l", 1), ("r", -1)):
    towards["hand_" + s] = np.array([q, 0, 0.0])
    towards["ball_" + s] = np.array([0, -1, 0.0])
turn, place = {}, {"pelvis": J["pelvis"].copy()}
for n in BONES:
    fixed = n[:5] in ("pelvi", "spine", "neck_", "head", "clavi")
    turn[n] = np.eye(3) if fixed else arc(J[AIM[n]] - J[n], towards[n])
    if n != "pelvis":
        p = PARENT[n]
        place[n] = place[p] + turn[p] @ (J[n] - J[p])
posed = np.zeros_like(co)
for i, n in enumerate(BONES):
    posed += W[:, i : i + 1] * ((co - J[n]) @ turn[n].T + place[n])
drop = posed[:, 2].min()
scale = REST["pelvis"][2] / (place["pelvis"][2] - drop)  # one hip height for all: strides fit
posed = (posed - [0, 0, drop]) * scale
place = {n: (p - [0, 0, drop]) * scale for n, p in place.items()}

# The generated hands are stretched out. As the skeleton rests, the arms point sideways, the
# thumbs forward and the palms down: roll the fingers up around the grip (src/actor/rig.rs).
GRIP = 0.082
ROLL = {"closed": 0.031, "loose": 0.085, "open": None}[a.hands]
for s, q in (("l", 1), ("r", -1)):
    own = W[:, BONES.index("hand_" + s)]
    near = posed - place["hand_" + s]
    far = (near[:, 0] * q > GRIP * 0.75) & (own > 0.5)
    if far.sum() < 12:
        continue
    # Lay the flat of the hand level first.
    flat = near[far][:, 1:] - near[far][:, 1:].mean(0)
    _, axes = np.linalg.eigh(flat.T @ flat)
    wide = axes[:, 1] * np.sign(axes[0, 1])
    lean = np.clip(math.atan2(wide[1], wide[0]), -0.9, 0.9)
    c, n = np.cos(-lean * own), np.sin(-lean * own)
    near[:, 1], near[:, 2] = near[:, 1] * c - near[:, 2] * n, near[:, 1] * n + near[:, 2] * c
    out, down = near[:, 0] * q - GRIP, -near[:, 2]
    fingers = (out > 0) & (own > 0.4)
    long = np.percentile(out[fingers], 98)
    middle = np.median(down[fingers & (out < long * 0.4)])
    if ROLL:
        turn_by = np.clip(out / ROLL, 0, min(long / ROLL, 3.4))
        arm = ROLL - np.clip(down - middle, -0.03, ROLL * 0.8)
        near[fingers, 0] = ((GRIP + arm * np.sin(turn_by)) * q)[fingers]
        near[fingers, 2] = -(middle + ROLL - arm * np.cos(turn_by))[fingers]
    print("HAND", s, "leans", round(math.degrees(lean)), "fingers", round(float(long), 3), "middle", round(float(middle), 3))
    posed += (near + place["hand_" + s] - posed) * np.clip(own * 2, 0, 1)[:, None]
move(mesh, posed)

bpy.data.objects.remove(camera)
bpy.data.objects.remove(fine)
only(src)
src.name = "Armature"
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
bpy.ops.object.mode_set(mode="EDIT")
bones = src.data.edit_bones
for b in list(bones):
    if b.name not in BONES + ["root"]:
        bones.remove(b)
for b in bones:
    b.use_connect = False
for n in BONES:
    b = bones[n]
    m, length = b.matrix.copy(), b.length
    m.translation = Vector(place[n])
    b.matrix = m
    b.length = length
bpy.ops.object.mode_set(mode="OBJECT")
light.vertex_groups.clear()
for i, n in enumerate(BONES):
    group = light.vertex_groups.new(name=n)
    for v in np.nonzero(W[:, i] > 0.004)[0]:
        group.add([int(v)], float(W[v, i]), "REPLACE")
light.name = "Body"
light.parent = src
light.modifiers.new("Armature", "ARMATURE").object = src
only(src, light)
target = a.out / f"{a.name}.glb"
bpy.ops.export_scene.gltf(filepath=str(target), use_selection=True, export_animations=False, export_materials="NONE", export_yup=True, export_skins=True, export_def_bones=False, export_tangents=False)
print("RIGGED", a.name, "triangles", len(mesh.polygons), "scale", round(scale, 3), "bytes", target.stat().st_size)
