"""Metal, light and camera for the pictures of the interface that Blender makes."""

import sys
import time
from pathlib import Path

import bpy
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "blender/kit"))
from shapes import BONE, BRONZE, CLOTH, COALS, GLOW, GOLD, IRON, PLANKS, STEEL, WAX  # noqa: E402

WINE = WAX
PX = 0.01  # metres of Blender for one pixel of the design


def socket_of(node, *names):
    for name in names:
        if name in node.inputs:
            return node.inputs[name]
    raise KeyError(names)


def metal(name, base, worn, rough, shine, soot, edge=2.6, grain=0.35):
    """Cast metal: bright where hands rubbed the edges, sooty where nobody reaches."""
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    t = mat.node_tree
    n, link = t.nodes, t.links.new
    bsdf = n["Principled BSDF"]

    def make(kind, **k):
        node = n.new(kind)
        for key_, value in k.items():
            setattr(node, key_, value)
        return node

    def math_(op, a, b=None, c=None, clamp=False):
        node = make("ShaderNodeMath", operation=op, use_clamp=clamp)
        for i, v in enumerate((a, b, c)):
            if v is None:
                continue
            if isinstance(v, (int, float)):
                node.inputs[i].default_value = v
            else:
                link(v, node.inputs[i])
        return node.outputs[0]

    def mix(share, a, b):
        node = make("ShaderNodeMix", data_type="RGBA")
        link(share, node.inputs[0])
        for i, v in ((6, a), (7, b)):
            if isinstance(v, tuple):
                node.inputs[i].default_value = (*v, 1)
            else:
                link(v, node.inputs[i])
        return node.outputs[2]

    place = make("ShaderNodeNewGeometry").outputs["Position"]

    def noise(scale, detail=3.0, rough_=0.55):
        node = make("ShaderNodeTexNoise")
        link(place, node.inputs["Vector"])
        socket_of(node, "Scale").default_value = scale
        socket_of(node, "Detail").default_value = detail
        socket_of(node, "Roughness").default_value = rough_
        return node.outputs[0]

    near = make("ShaderNodeAmbientOcclusion", samples=6, inside=True)
    near.inputs["Distance"].default_value = edge * PX
    deep = make("ShaderNodeAmbientOcclusion", samples=6)
    deep.inputs["Distance"].default_value = 13 * PX
    patch, fine = noise(9.0), noise(70.0, 4.0, 0.65)
    rub = math_("MULTIPLY_ADD", math_("SUBTRACT", 1.0, near.outputs["AO"]), 2.6, math_("MULTIPLY_ADD", patch, 1.1, -0.72), clamp=True)
    rub = math_("MULTIPLY", rub, math_("MULTIPLY_ADD", fine, 0.8, 0.45), clamp=True)
    dirt = math_("MULTIPLY_ADD", math_("SUBTRACT", 1.0, deep.outputs["AO"]), 1.7, math_("MULTIPLY_ADD", patch, 0.9, -0.62), clamp=True)
    dirt = math_("MULTIPLY", dirt, soot, clamp=True)
    tint = make("ShaderNodeVertexColor", layer_name="c").outputs[0]
    scale = make("ShaderNodeMix", data_type="RGBA", blend_type="MULTIPLY")
    scale.inputs[0].default_value = 1.0
    link(mix(rub, base, worn), scale.inputs[6])
    link(tint, scale.inputs[7])
    link(mix(dirt, scale.outputs[2], (0.010, 0.008, 0.007)), socket_of(bsdf, "Base Color"))
    link(math_("MULTIPLY_ADD", dirt, -0.85, 1.0), socket_of(bsdf, "Metallic"))
    r = math_("ADD", math_("MULTIPLY_ADD", rub, shine - rough, rough), math_("MULTIPLY_ADD", fine, 0.22, -0.11))
    link(math_("ADD", r, math_("MULTIPLY", dirt, 0.45), clamp=True), socket_of(bsdf, "Roughness"))
    bump = make("ShaderNodeBump")
    bump.inputs["Strength"].default_value = grain
    bump.inputs["Distance"].default_value = 0.9 * PX
    link(math_("ADD", fine, math_("MULTIPLY", noise(26.0, 2.0), 0.9)), bump.inputs["Height"])
    link(bump.outputs[0], socket_of(bsdf, "Normal"))
    return mat


def glow(name):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    t = mat.node_tree
    bsdf = t.nodes["Principled BSDF"]
    tint = t.nodes.new("ShaderNodeVertexColor")
    tint.layer_name = "c"
    mul = t.nodes.new("ShaderNodeMix")
    mul.data_type, mul.blend_type = "RGBA", "MULTIPLY"
    mul.inputs[0].default_value = 1.0
    mul.inputs[6].default_value = (1, 1, 1, 1)
    t.links.new(tint.outputs[0], mul.inputs[7])
    socket_of(bsdf, "Base Color").default_value = (0.25, 0.05, 0.01, 1)
    socket_of(bsdf, "Roughness").default_value = 0.25
    t.links.new(mul.outputs[2], socket_of(bsdf, "Emission Color", "Emission"))
    face = t.nodes.new("ShaderNodeLayerWeight")
    face.inputs[0].default_value = 0.35
    lit = t.nodes.new("ShaderNodeMath")
    lit.operation = "MULTIPLY_ADD"
    t.links.new(face.outputs["Facing"], lit.inputs[0])
    lit.inputs[1].default_value, lit.inputs[2].default_value = -0.85, 1.25
    t.links.new(lit.outputs[0], socket_of(bsdf, "Emission Strength"))
    return mat


def stuff(name, base, rough, coarse, grain, deep=0.5, sheen=0.0):
    """Leather, cloth, wood, bone: no metal, dark in its folds."""
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    t = mat.node_tree
    n, link = t.nodes, t.links.new
    bsdf = n["Principled BSDF"]
    at = n.new("ShaderNodeNewGeometry").outputs["Position"]
    wave = n.new("ShaderNodeTexNoise")
    link(at, wave.inputs["Vector"])
    socket_of(wave, "Scale").default_value, socket_of(wave, "Detail").default_value = coarse, 5.0
    near = n.new("ShaderNodeAmbientOcclusion")
    near.samples = 6
    near.inputs["Distance"].default_value = 9 * PX
    shade = n.new("ShaderNodeMath")
    shade.operation = "MULTIPLY_ADD"
    link(near.outputs["AO"], shade.inputs[0])
    shade.inputs[1].default_value, shade.inputs[2].default_value = deep, 1 - deep
    spot = n.new("ShaderNodeMath")
    spot.operation = "MULTIPLY_ADD"
    link(wave.outputs[0], spot.inputs[0])
    spot.inputs[1].default_value, spot.inputs[2].default_value = 1.1, 0.45
    both = n.new("ShaderNodeMath")
    both.operation = "MULTIPLY"
    link(shade.outputs[0], both.inputs[0])
    link(spot.outputs[0], both.inputs[1])
    tint = n.new("ShaderNodeVertexColor")
    tint.layer_name = "c"
    colour = n.new("ShaderNodeVectorMath")
    colour.operation = "MULTIPLY"
    link(tint.outputs[0], colour.inputs[0])
    colour.inputs[1].default_value = base
    final = n.new("ShaderNodeVectorMath")
    final.operation = "SCALE"
    link(colour.outputs[0], final.inputs[0])
    link(both.outputs[0], final.inputs["Scale"])
    link(final.outputs[0], socket_of(bsdf, "Base Color"))
    socket_of(bsdf, "Roughness").default_value = rough
    socket_of(bsdf, "Coat Weight", "Clearcoat").default_value = sheen
    bump = n.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value, bump.inputs["Distance"].default_value = grain, 0.8 * PX
    link(wave.outputs[0], bump.inputs["Height"])
    link(bump.outputs[0], socket_of(bsdf, "Normal"))
    return mat


def lamp(name, at, size, colour, power, away=1.0):
    from mathutils import Vector

    at = [v * away for v in at]
    data = bpy.data.lights.new(name, "AREA")
    data.shape, data.size, data.size_y = "RECTANGLE", size[0] * away, size[1] * away
    data.color, data.energy = colour, power * away * away
    o = bpy.data.objects.new(name, data)
    o.location = at
    o.rotation_euler = (Vector((0, 0, 0)) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
    bpy.context.scene.collection.objects.link(o)


def stage(samples, far=False, things=False):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.device, sc.cycles.samples, sc.cycles.use_denoising = "CPU", samples, True
    sc.cycles.max_bounces, sc.cycles.use_adaptive_sampling = 4, True
    sc.render.film_transparent = True
    sc.render.image_settings.file_format, sc.render.image_settings.color_mode, sc.render.image_settings.color_depth = "PNG", "RGBA", "8"
    sc.view_settings.view_transform, sc.view_settings.look = "Standard", "None"
    sc.world = bpy.data.worlds.new("w")
    sc.world.use_nodes = True
    back = sc.world.node_tree.nodes["Background"]
    back.inputs[0].default_value, back.inputs[1].default_value = (0.10, 0.13, 0.19, 1), 0.12
    # The fire at the upper left, the moon at the upper right, a little of the ground. A border that
    # is tiled later is lit from very far, so that all of its length looks the same.
    q = 12.0 if far else 1.0
    lamp("fire", (-6.0, 7.5, 7.0), (3.4, 2.6), (1.0, 0.72, 0.44), 900, q)
    lamp("fire low", (-9.0, 3.0, 2.0), (1.6, 7.0), (1.0, 0.56, 0.26), 520, q)
    lamp("moon", (8.5, 7.5, 1.6), (1.6, 8.0), (0.34, 0.54, 1.0), 1100, q)
    lamp("sky", (1.0, 4.0, 14.0), (9.0, 6.0), (0.62, 0.72, 0.95), 420, q)
    lamp("ground", (0.0, -9.0, 4.0), (9.0, 1.4), (1.0, 0.42, 0.16), 160, q)
    if things:
        # A thing is looked at: it is polished more, and more light falls on it.
        lamp("window", (-4.0, 3.0, 12.0), (8.0, 6.0), (1.0, 0.92, 0.82), 420)
        lamp("rim", (5.0, 5.0, -3.0), (2.0, 5.0), (0.45, 0.66, 1.0), 700)
        lamp("rim warm", (-5.5, 1.0, -3.0), (1.6, 5.0), (1.0, 0.60, 0.30), 420)
        return {
            BRONZE: metal("bronze", (0.085, 0.060, 0.040), (0.72, 0.47, 0.22), 0.36, 0.22, 0.9, 1.6),
            GOLD: metal("gold", (0.52, 0.32, 0.11), (1.0, 0.76, 0.40), 0.30, 0.16, 0.9, 1.2, 0.15),
            IRON: metal("iron", (0.050, 0.050, 0.056), (0.42, 0.38, 0.34), 0.42, 0.26, 0.8, 1.6),
            STEEL: metal("steel", (0.30, 0.31, 0.33), (0.86, 0.85, 0.82), 0.30, 0.16, 0.8, 1.4, 0.2),
            CLOTH: stuff("cloth", (0.95, 0.95, 0.95), 0.58, 30.0, 0.7),
            PLANKS: stuff("wood", (0.24, 0.17, 0.12), 0.62, 22.0, 0.6),
            BONE: stuff("bone", (0.62, 0.53, 0.40), 0.42, 16.0, 0.25, 0.62, 0.25),
            COALS: glow("coals"),
            GLOW: glow("glow"),
            WINE: wine("wine"),
        }
    return {
        BRONZE: metal("bronze", (0.040, 0.032, 0.026), (0.62, 0.41, 0.20), 0.40, 0.22, 1.0),
        GOLD: metal("gold", (0.34, 0.20, 0.070), (0.95, 0.68, 0.33), 0.38, 0.18, 1.0, 1.4, 0.2),
        IRON: metal("iron", (0.024, 0.024, 0.027), (0.20, 0.17, 0.14), 0.50, 0.32, 0.8),
        GLOW: glow("glow"),
        WINE: wine("wine"),
    }


def wine(name):
    """Red glass lit from within."""
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    t = mat.node_tree
    bsdf = t.nodes["Principled BSDF"]
    socket_of(bsdf, "Base Color").default_value = (0.16, 0.002, 0.004, 1)
    socket_of(bsdf, "Roughness").default_value = 0.08
    face = t.nodes.new("ShaderNodeLayerWeight")
    face.inputs[0].default_value = 0.42
    ramp = t.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].color = (0.72, 0.012, 0.010, 1)
    ramp.color_ramp.elements[1].color = (0.020, 0.0, 0.001, 1)
    t.links.new(face.outputs["Facing"], ramp.inputs[0])
    t.links.new(ramp.outputs[0], socket_of(bsdf, "Emission Color", "Emission"))
    socket_of(bsdf, "Emission Strength").default_value = 0.55
    return mat


def place(m, mats):
    p, nrm, _, tint, mat, f = m.arrays()
    p = p * PX
    a, b, c = p[f[:, 0]], p[f[:, 1]], p[f[:, 2]]
    f = f[np.linalg.norm(np.cross(b - a, c - a), axis=1) > 1e-10]
    me = bpy.data.meshes.new(m.name)
    me.from_pydata(p.tolist(), [], f.tolist())
    me.normals_split_custom_set_from_vertices(nrm.tolist())
    c = me.color_attributes.new("c", "FLOAT_COLOR", "POINT")
    c.data.foreach_set("color", np.column_stack([tint, np.ones(len(p))]).astype(np.float32).ravel())
    kinds = sorted(set(mat[:, 0].astype(int)))
    for k in kinds:
        me.materials.append(mats[k])
    me.polygons.foreach_set("material_index", [kinds.index(int(mat[t[0], 0])) for t in f])
    o = bpy.data.objects.new(m.name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def shoot(path, m, w, h, scale, samples, far=False, things=False):
    """One picture of a mesh that lies between 0, 0 and w, h."""
    begin = time.time()
    mats = stage(samples, far, things)
    o = place(m, mats)
    o.location = (-w / 2 * PX, -h / 2 * PX, 0)
    sc = bpy.context.scene
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.data.type, cam.data.ortho_scale, cam.data.clip_end = "ORTHO", max(w, h) * PX, 1000
    cam.location = (0, 0, 40)
    sc.collection.objects.link(cam)
    sc.camera = cam
    sc.render.resolution_x, sc.render.resolution_y = round(w * scale), round(h * scale)
    sc.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    print(f"{path.stem}: {len(m.arrays()[5])} triangles, {time.time() - begin:.0f} s", flush=True)
