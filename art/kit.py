# SPDX-License-Identifier: GPL-3.0-or-later
"""Build and animate a Rigify kitten. Run in Blender with --factory-startup."""

from __future__ import annotations

import json
from collections.abc import Callable
from importlib import import_module
from math import cos, pi, sin
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

Point = tuple[float, float, float]
Key = Callable[[str, str, Point], None]
OUT = Path(__file__).resolve().parents[1] / 'target' / 'kit'
TAU = 2 * pi
CLIPS = {'run': 48, 'sit': 64, 'idle': 192, 'tap': 64, 'lie': 104, 'sleep': 96}


def make_rig() -> bpy.types.Object:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.preferences.addon_enable(module='rigify')
    cat = import_module('rigify.metarigs.Animals.cat')
    bpy.ops.object.armature_add()
    meta = bpy.context.object
    meta.name = 'metarig'
    bpy.ops.object.mode_set(mode='EDIT')
    meta.data.edit_bones.remove(meta.data.edit_bones[0])
    cat.create(meta)
    bpy.ops.object.mode_set(mode='EDIT')
    chain = [meta.data.edit_bones[f'tail.{i:03d}'] for i in range(1, 5)]
    lengths = [b.vector.copy() * 0.77 for b in chain]
    for bone, delta in zip(chain, lengths, strict=True):
        bone.tail = bone.head + delta
    bpy.ops.object.mode_set(mode='OBJECT')
    bpy.ops.pose.rigify_generate()
    rig = bpy.context.object
    rig.name = 'Kit'
    return rig


def paint(name: str, color: Point, shaded: bool = False) -> bpy.types.Material:
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    graph = mat.node_tree
    graph.nodes.clear()

    def node(kind: str, x: int) -> bpy.types.Node:
        n = graph.nodes.new(kind)
        n.location.x = x
        return n

    output = node('ShaderNodeOutputMaterial', 620)
    ink = node('ShaderNodeEmission', 380)
    ink.inputs[0].default_value = (*color, 1)
    if shaded:
        diffuse = node('ShaderNodeBsdfDiffuse', -420)
        rgb = node('ShaderNodeShaderToRGB', -240)
        ramp = node('ShaderNodeValToRGB', -40)
        ramp.color_ramp.interpolation = 'EASE'
        stops = ramp.color_ramp.elements
        stops[0].position = 0.03
        stops[1].position = 0.7
        stops.new(0.36)
        for stop, level in zip(stops, [0.43, 0.74, 1.19], strict=True):
            stop.color = (*(v * level for v in color), 1)
        graph.links.new(diffuse.outputs[0], rgb.inputs[0])
        graph.links.new(rgb.outputs[0], ramp.inputs[0])
        graph.links.new(ramp.outputs[0], ink.inputs[0])
    graph.links.new(ink.outputs[0], output.inputs[0])
    return mat


class Skin:
    def __init__(self, rig: bpy.types.Object) -> None:
        self.rig = rig
        self.points = []
        self.faces = []
        self.weights = []
        self.colors = []

    def vertex(self, point: Vector, weights: dict[str, float]) -> None:
        self.points.append(point)
        self.weights.append(weights)

    def surface(
        self, rings: list[tuple[list[Vector], dict[str, float]]], material: int
    ) -> None:
        # Rings wind counterclockwise about the local longitudinal axis.
        start = len(self.points)
        count = len(rings[0][0])
        for i, (ring, weights) in enumerate(rings):
            for p in ring:
                self.vertex(p, weights)
            if not i:
                continue
            for k in range(count):
                a = start + (i - 1) * count + k
                b = start + (i - 1) * count + (k + 1) % count
                self.faces.append((a, b, b + count, a + count))
                self.colors.append(material)

    def oval(
        self,
        bone: str,
        center: Point | Vector,
        radii: Point,
        mat: int = 0,
        *,
        lean: float = 0,
        taper: float = 0,
        yaw: float = 0,
    ) -> None:
        rings = []
        for j in range(13):
            lat = pi * (j / 12 - 0.5)
            z = sin(lat)
            ring = []
            for i in range(20):
                a = TAU * i / 20
                p = Vector((
                    radii[0] * cos(a) * cos(lat) * (1 - taper * z) + lean * z,
                    radii[1] * sin(a) * cos(lat),
                    radii[2] * z,
                ))
                ring.append(Vector(center) + Matrix.Rotation(yaw, 3, 'Z') @ p)
            rings.append((ring, {bone: 1.0}))
        self.surface(rings, mat)

    def chain(
        self, names: list[str], radii: list[float], reverse: bool = False
    ) -> None:
        bones = [self.rig.data.bones['DEF-' + n] for n in names]
        rings = []
        for i, b in enumerate(bones):
            a, b_end = (
                (b.tail_local, b.head_local)
                if reverse
                else (b.head_local, b.tail_local)
            )
            axis = (b_end - a).normalized()
            v = axis.cross(Vector((1, 0, 0))).normalized()
            u = v.cross(axis)
            for k in range(5 if i == len(bones) - 1 else 4):
                t = k / 4
                c = a.lerp(b_end, t)
                radius = radii[i] * (1 - t) + radii[i + 1] * t
                weights = {names[i]: 1.0}
                if k == 0 and i:
                    weights = {names[i - 1]: 0.5, names[i]: 0.5}
                ring = [
                    c + radius * (u * cos(TAU * j / 16) + v * sin(TAU * j / 16))
                    for j in range(16)
                ]
                rings.append((ring, weights))
        self.surface(rings, 0)

    def bind(self) -> bpy.types.Object:
        mesh = bpy.data.meshes.new('Tuxedo')
        mesh.from_pydata(self.points, [], self.faces)
        ob = bpy.data.objects.new(mesh.name, mesh)
        bpy.context.collection.objects.link(ob)
        for material in [
            paint('Ink', (0.017, 0.016, 0.036), True),
            paint('Socks', (1, 0.96, 0.87), True),
            paint('Honey', (1, 0.63, 0.09)),
            paint('Pupil', (0.003, 0.003, 0.009)),
            paint('Light', (1, 0.99, 0.9)),
            paint('Rose', (0.88, 0.34, 0.32)),
            paint('Ear', (0.27, 0.108, 0.15)),
        ]:
            mesh.materials.append(material)
        for p, m in zip(mesh.polygons, self.colors, strict=True):
            p.use_smooth = True
            p.material_index = m
        groups = {}
        for index, weights in enumerate(self.weights):
            for key, weight in weights.items():
                if key not in groups:
                    groups[key] = ob.vertex_groups.new(name='DEF-' + key)
                groups[key].add([index], weight, 'REPLACE')
        basis = ob.shape_key_add(name='Basis')
        blink = ob.shape_key_add(name='Blink')
        for poly, mat in zip(mesh.polygons, self.colors, strict=True):
            if mat in {2, 3, 4}:
                for index in poly.vertices:
                    p = basis.data[index].co
                    blink.data[index].co.z = 0.294 + 0.06 * (p.z - 0.294)
        start = CLIPS['run'] + CLIPS['sit']
        for f, v in [
            (0, 0),
            (77, 0),
            (86, 1),
            (91, 1),
            (105, 0),
            (CLIPS['idle'], 0),
        ]:
            blink.value = v
            blink.keyframe_insert('value', frame=start + f)
        deform = ob.modifiers.new('Rigify', 'ARMATURE')
        deform.object = self.rig
        deform.use_deform_preserve_volume = True
        return ob


def kitten(rig: bpy.types.Object) -> bpy.types.Object:
    skin = Skin(rig)
    ball = skin.oval
    skin.chain(
        [
            'spine',
            'spine.001',
            'spine.002',
            'spine.003',
            'spine.004',
            'spine.005',
        ],
        [0.081, 0.105, 0.097, 0.098, 0.09, 0.081, 0.073],
    )
    ball('spine', (0, 0.103, 0.23), (0.092, 0.107, 0.108))
    ball('spine.003', (0, -0.11, 0.207), (0.086, 0.089, 0.091))
    ball('spine.003', (0, -0.164, 0.2), (0.054, 0.054, 0.08), 1)
    skull = 'spine.006'
    start = len(skin.faces)
    ball(skull, (0, -0.214, 0.297), (0.121, 0.135, 0.137))
    for index in range(start, len(skin.faces)):
        center = sum((skin.points[k] for k in skin.faces[index]), Vector()) / 4
        if center.z < 0.197 - 3 * center.x**2 and center.y < -0.226:
            skin.colors[index] = 1
    ball(skull, (0, -0.342, 0.255), (0.009, 0.007, 0.007), 5)
    for sign in (-1, 1):
        ball(skull, (sign * 0.006, -0.341, 0.245), (0.007, 0.003, 0.0023), 6)
    for s, suffix in [(1, '.L'), (-1, '.R')]:
        ball(
            skull,
            (s * 0.07, -0.205, 0.392),
            (0.036, 0.038, 0.079),
            lean=s * 0.014,
            taper=0.57,
        )
        ball(
            skull,
            (s * 0.074, -0.229, 0.41),
            (0.02, 0.013, 0.043),
            6,
            lean=s * 0.008,
            taper=0.42,
        )
        ball(
            skull,
            (s * 0.044, -0.337, 0.294),
            (0.025, 0.009, 0.034),
            2,
            yaw=s * 0.37,
        )
        ball(
            skull,
            (s * 0.044, -0.342, 0.294),
            (0.019, 0.008, 0.027),
            3,
            yaw=s * 0.37,
        )
        ball(
            skull, (s * 0.044 - 0.007, -0.35, 0.306), (0.0062, 0.004, 0.008), 4
        )
        for rear in [True, False]:
            keys = (
                ['thigh', 'shin', 'foot']
                if rear
                else ['upper_arm', 'forearm', 'hand']
            )
            bones = [
                key + suffix + part for key in keys for part in ['', '.001']
            ]
            skin.chain(
                bones,
                [0.049, 0.046, 0.036, 0.03, 0.025, 0.022, 0.018]
                if rear
                else [0.033, 0.031, 0.029, 0.026, 0.023, 0.02, 0.018],
            )
            root = rig.data.bones['DEF-' + bones[0]].head_local
            ball(
                bones[0],
                root,
                (0.052, 0.056, 0.063) if rear else (0.035, 0.036, 0.039),
            )
            toe = ('r_toe' if rear else 'f_toe') + suffix
            p = rig.data.bones['DEF-' + toe].head_local.copy()
            p.z = 0.022
            p.y -= 0.009
            ball(toe, p, (0.024, 0.032, 0.022), 1)
    skin.chain(
        ['tail.001', 'tail.002', 'tail.003', 'tail.004'],
        [0.032, 0.033, 0.032, 0.03, 0.027],
        True,
    )
    ball(
        'tail.004',
        rig.data.bones['DEF-tail.004'].head_local,
        (0.027, 0.027, 0.03),
    )
    return skin.bind()


def smooth(x: float) -> float:
    x = min(1, max(0, x))
    return x * x * (3 - 2 * x)


def paw(phase: float) -> tuple[float, float]:
    # Stance sweeps backwards at constant ground speed. Match its tangent at lift and contact.
    stance = 0.28
    stride = 0.373
    if phase < stance:
        return stride * (phase - stance / 2), 0
    t = (phase - stance) / (1 - stance)
    return stride * (phase - stance / 2 - smooth(t)), 0.089 * sin(pi * t) ** 2


def place_feet(
    key: Key, cycle: float, run: float, sit: float, tap: float
) -> None:
    for side, lead in [('.L', 0), ('.R', 0.085)]:
        direction = 1 if side == '.L' else -1
        for rear in [True, False]:
            p = (cycle - lead - (0.86 if rear else 0.41)) % 1
            dy, dz = paw(p)
            active = tap if side == '.R' and not rear else 0
            key(
                ('foot_ik' if rear else 'hand_ik') + side,
                'location',
                (
                    direction * (0.017 if rear else 0.012),
                    run * dy
                    - (0.055 if rear else 0.024) * sit
                    - 0.087 * active,
                    run * dz + 0.108 * active,
                ),
            )


def lie_down(
    key: Key, target: bpy.types.Object, action: str, phase: float, frame: int
) -> None:
    settling = action == 'lie'
    fold = smooth(phase / 0.78) if settling else 1.0
    nod = smooth((phase - 0.24) / 0.76) if settling else 1.0
    reach = smooth(phase / 0.46) if settling else 1.0
    breath = 0.0 if settling else sin(TAU * phase)
    key(
        'torso',
        'location',
        (0, 0.016 - 0.012 * fold, -0.047 - 0.088 * fold + 0.004 * breath),
    )
    key('hips', 'rotation_euler', (-1.08 + 1.01 * fold, 0, 0))
    key('chest', 'rotation_euler', (-0.49 + 0.60 * fold + 0.03 * breath, 0, 0))
    key('neck', 'rotation_euler', (0.18 + 0.21 * nod, 0, 0))
    target.location = (0, -1.25, 0.451 - 0.40 * nod)
    target.keyframe_insert('location', frame=frame)
    for side, sign in [('.L', 1), ('.R', -1)]:
        key(
            'foot_ik' + side,
            'location',
            (sign * 0.017, -0.055 - 0.042 * fold, 0),
        )
        key(
            'hand_ik' + side,
            'location',
            (
                sign * (0.012 + 0.012 * reach),
                -0.024 - 0.105 * reach,
                0.018 * reach * (1 - reach),
            ),
        )
    for i, pitch in enumerate([-0.06, -0.07, 0.06, 0.26]):
        swish = (
            0
            if settling
            else 0.08 * (sin(TAU * phase - i * 0.7) + sin(i * 0.7))
        )
        key(
            f'tail.{i + 1:03d}',
            'rotation_euler',
            (
                pitch - 0.04 * fold,
                0,
                0.09
                + 0.082 * i
                + 0.048 * sin(-i * 1.15)
                + i * 0.035 * fold
                + swish,
            ),
        )


def animate(rig: bpy.types.Object) -> None:
    bones = rig.pose.bones

    def key(name: str, channel: str, values: Point) -> None:
        bone = bones[name]
        bone.rotation_mode = 'XYZ'
        setattr(bone, channel, values)
        bone.keyframe_insert(channel, frame=frame, group=name)

    for side in ['.L', '.R']:
        for part in ['upper_arm_parent', 'thigh_parent']:
            bones[part + side]['IK_FK'] = 0
    target = bpy.data.objects.new('Focus', None)
    bpy.context.collection.objects.link(target)
    constraint = bones['head'].constraints.new('DAMPED_TRACK')
    constraint.target = target
    constraint.track_axis = 'TRACK_Y'
    constraint.influence = 0.85
    frame = 0
    for action, count in CLIPS.items():
        for i in range(count):
            frame += 1
            t = i / (count - 1 if action in {'sit', 'lie'} else count)
            if action in {'lie', 'sleep'}:
                lie_down(key, target, action, t, frame)
                continue
            run = (
                1
                if action == 'run'
                else 1 - smooth(t * 3)
                if action == 'sit'
                else 0
            )
            sit = smooth(t) if action == 'sit' else float(action != 'run')
            tap = sin(pi * t) ** 2 if action == 'tap' else 0
            cycle = t if action == 'run' else 0
            a = TAU * cycle
            idle = TAU * t if action == 'idle' else 0
            lift = run * (0.5 + 0.5 * cos(a - 2.1)) ** 2
            key(
                'torso',
                'location',
                (
                    0,
                    0.016 * sit,
                    -0.013 - 0.034 * sit + 0.032 * lift + 0.003 * sin(idle),
                ),
            )
            key(
                'hips',
                'rotation_euler',
                (-1.08 * sit + 0.08 * run * sin(a), 0, 0.04 * run * sin(a)),
            )
            key(
                'chest',
                'rotation_euler',
                (-0.49 * sit - 0.12 * run * sin(a), 0, -0.05 * run * sin(a)),
            )
            key(
                'neck',
                'rotation_euler',
                (-0.1 * run * cos(a - 2.1) + 0.18 * sit, 0, 0),
            )
            target.location = (
                0.13 * sin(idle),
                -1.25,
                0.451 + 0.025 * sin(idle) - 0.08 * tap,
            )
            target.keyframe_insert('location', frame=frame)
            place_feet(key, cycle, run, sit, tap)
            for index, rest in enumerate([0.3, -0.14, 0.09, 0.16]):
                pitch = (
                    rest
                    + run * 0.064 * sin(a - index * 0.73)
                    - sit * [0.36, -0.07, 0.03, -0.1][index]
                )
                swivel = sit * (
                    0.09 + 0.082 * index + 0.048 * sin(idle - index * 1.15)
                )
                key(
                    'tail.00' + str(index + 1),
                    'rotation_euler',
                    (pitch, 0, swivel),
                )
    scene = bpy.context.scene
    scene['clips'] = json.dumps(CLIPS)
    scene.frame_start = 1
    scene.frame_end = frame
    scene.render.fps = 120
    scene.frame_set(1)


def studio() -> None:
    scene = bpy.context.scene
    scene.render.engine = 'BLENDER_EEVEE'
    scene.eevee.taa_render_samples = 4
    scene.render.film_transparent = True
    scene.render.image_settings.file_format = 'PNG'
    scene.render.image_settings.color_mode = 'RGBA'
    scene.view_settings.view_transform = 'Standard'
    bpy.ops.object.light_add(type='SUN', location=(0, 0, 3))
    light = bpy.context.object
    light.rotation_euler = (0.65, -0.49, -0.25)
    light.data.energy = 2.8
    light.data.use_shadow = False
    bpy.ops.object.camera_add(location=(0, -3, 0.17))
    scene.camera = bpy.context.object
    scene.camera.rotation_euler.x = pi / 2
    scene.camera.data.type = 'ORTHO'
    scene.camera.data.ortho_scale = 0.93
    scene.render.resolution_percentage = 100
    scene.render.resolution_x = scene.render.resolution_y = 480


def main() -> None:
    OUT.mkdir(exist_ok=True, parents=True)
    rig = make_rig()
    kitten(rig)
    animate(rig)
    studio()
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT / 'kit.blend'))


if __name__ == '__main__':
    main()
