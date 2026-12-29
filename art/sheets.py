# SPDX-License-Identifier: GPL-3.0-or-later
"""EEVEE sprite sheets from the evaluated Rigify mesh. Run with Blender."""

from __future__ import annotations

import json
import sys
from collections.abc import Iterable
from math import cos, pi, sin
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

OUT = Path(__file__).resolve().parents[1] / 'target' / 'kit'
DEST = OUT / 'layers'
UNIT = 0.79
CENTER_Y = 0.018
SIZE = 112
ANGLES = 20
YAW = 1.36
PIVOT = 32
ENTRIES = 8


def flat_body(skin: bpy.types.Object) -> None:
    # Leave the head out of the depth pass. Its silhouette comes from the Ink drawing.
    group = skin.vertex_groups['DEF-spine.006'].index
    mesh = bmesh.new()
    mesh.from_mesh(skin.data)
    deform = mesh.verts.layers.deform.active
    bmesh.ops.delete(
        mesh,
        geom=[v for v in mesh.verts if group in v[deform]],
        context='VERTS',
    )
    mesh.to_mesh(skin.data)
    mesh.free()
    for name, color in [
        ('Ink', (0.00857, 0.00802, 0.01681)),
        ('Socks', (1, 0.947, 0.831)),
    ]:
        tree = bpy.data.materials[name].node_tree
        ink = next(n for n in tree.nodes if n.type == 'EMISSION')
        socket = ink.inputs[0]
        for link in list(socket.links):
            tree.links.remove(link)
        socket.default_value = (*color, 1)


def head_pose(ob: bpy.types.Object) -> list[float]:
    # Ignore contact-sheet offsets; measure from the camera axis of one tile.
    point = Vector(ob['skull'])
    point.y -= CENTER_Y
    delta = ob.matrix_world.to_3x3() @ point
    return [
        0.5 + delta.x / UNIT,
        0.5 - (delta.z - bpy.context.scene.camera.location.z) / UNIT,
        ob['heading'],
        ob['roll'],
        ob['blink'],
    ]


def snapshot(skin: bpy.types.Object) -> bpy.types.Object:
    graph = bpy.context.evaluated_depsgraph_get()
    mesh = bpy.data.meshes.new_from_object(skin.evaluated_get(graph))
    snap = bpy.data.objects.new('Pose', mesh)
    bone = bpy.data.objects['Kit'].pose.bones['DEF-spine.006']
    transform = bone.matrix @ bone.bone.matrix_local.inverted()
    snap['skull'] = transform @ Vector((0, -0.227, 0.297))
    snap['heading'] = transform.to_euler('XYZ').z
    snap['roll'] = transform.to_euler('XYZ').y
    snap['blink'] = skin.data.shape_keys.key_blocks['Blink'].value
    bpy.context.scene.collection.objects.link(snap)
    return snap


def capture(
    scene: bpy.types.Scene, skin: bpy.types.Object, frames: Iterable[int]
) -> list[bpy.types.Object]:
    parts = []
    for frame in frames:
        scene.frame_set(frame)
        parts.append(snapshot(skin))
    return parts


def left_rest(
    scene: bpy.types.Scene, skin: bpy.types.Object, frames: range
) -> list[bpy.types.Object]:
    # Sweep behind the rump on either side, keeping the toes in their original stance.
    parts = []
    bones = bpy.data.objects['Kit'].pose.bones
    for frame in frames:
        scene.frame_set(frame)
        for i in range(1, 5):
            bones[f'tail.{i:03d}'].rotation_euler.z *= -1
        bpy.context.view_layer.update()
        parts.append(snapshot(skin))
    return parts


def sheet(
    scene: bpy.types.Scene,
    parts: list[bpy.types.Object],
    angles: list[float],
    path: Path,
    size: int,
) -> None:
    cols = 8
    rows = len(parts) // cols
    unit = UNIT
    scene.render.resolution_x = size * cols
    scene.render.resolution_y = size * rows
    scene.camera.data.ortho_scale = unit * max(cols, rows)
    view = Matrix.Rotation(-0.18, 4, 'X')
    compress = Matrix.Diagonal((1, 0.71, 0.68, 1))
    for i, (ob, angle) in enumerate(zip(parts, angles, strict=True)):
        offset = Matrix.Translation((
            (i % cols - 3.5) * unit,
            0,
            (rows / 2 - i // cols - 0.5) * unit,
        ))
        ob.matrix_world = (
            offset
            @ view
            @ Matrix.Rotation(angle, 4, 'Z')
            @ compress
            @ Matrix.Translation((0, -CENTER_Y, 0))
        )
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def write_sheet(
    scene: bpy.types.Scene,
    parts: list[bpy.types.Object],
    angles: list[float],
    dest: Path,
) -> None:
    sheet(scene, parts, angles, dest.with_suffix('.png'), SIZE * 2)
    poses = [
        head_pose(ob) + [angle] for ob, angle in zip(parts, angles, strict=True)
    ]
    dest.with_suffix('.json').write_text(json.dumps(poses))


def release(parts: list[bpy.types.Object]) -> None:
    for ob in parts:
        mesh = ob.data
        bpy.data.objects.remove(ob, do_unlink=True)
        bpy.data.meshes.remove(mesh)


def pivot(
    scene: bpy.types.Scene,
    skin: bpy.types.Object,
    start: int,
    side: int,
    period: int,
) -> None:
    parts = []
    angles = []
    focus = bpy.data.objects['Focus']
    for i in range(PIVOT):
        scene.frame_set(1 + (start + i) % period)
        u = i / (PIVOT - 1)
        angles.append(side * YAW * cos(pi * u))
        bones = bpy.data.objects['Kit'].pose.bones
        # Lead with the gaze. The hips bank against the shoulders as the tail trails.
        lead = -side * sin(pi * u) ** 2
        focus.delta_location.x = lead * 0.64
        bones['neck'].rotation_euler.z -= 0.13 * lead
        bones['chest'].rotation_euler.z += 0.22 * lead
        bones['hips'].rotation_euler.z -= 0.19 * lead
        bones['tail.001'].rotation_euler.z -= 0.34 * lead
        bones['torso'].location.z -= 0.012 * abs(lead)
        bpy.context.view_layer.update()
        parts.append(snapshot(skin))
    focus.delta_location.x = 0
    write_sheet(scene, parts, angles, DEST / f'pivot{side}_{start}.webp')
    release(parts)


def main() -> None:
    bpy.ops.wm.open_mainfile(filepath=str(OUT / 'kit.blend'), load_ui=False)
    scene = bpy.context.scene
    clips = json.loads(scene['clips'])
    skin = bpy.data.objects['Tuxedo']
    skin.hide_render = True
    flat_body(skin)
    if '--sample' in sys.argv:
        ids = [
            1,
            9,
            16,
            21,
            24,
            30,
            36,
            42,
            1,
            12,
            20,
            24,
            37,
            42,
            47,
            48,
            49,
            65,
            76,
            85,
            100,
            112,
            190,
            340,
        ]
        parts = capture(scene, skin, ids)
        sheet(
            scene,
            parts,
            [1.3] * 8 + [0, 0.15, 0.35, 0.6, 0.8, 0.9, 1, 1.25] + [0.68] * 8,
            OUT / 'check.png',
            224,
        )
        return
    DEST.mkdir(exist_ok=True, parents=True)
    frame = 1
    for action, count in clips.items():
        keys = range(frame, frame + count)
        frame += count
        if '--rest' in sys.argv and action not in {'lie', 'sleep'}:
            continue
        parts = capture(scene, skin, keys)
        views = (
            range(-ANGLES, ANGLES + 1) if action == 'run' else (ANGLES // 2,)
        )
        for index in views:
            write_sheet(
                scene,
                parts,
                [YAW * index / ANGLES] * count,
                DEST / f'{action}{index}.webp',
            )
        release(parts)
        if action != 'run':
            left = left_rest(scene, skin, keys)
            write_sheet(
                scene,
                left,
                [-YAW / 2] * count,
                DEST / f'{action}{-ANGLES // 2}.webp',
            )
            release(left)
    for side in () if '--rest' in sys.argv else (-1, 1):
        for start in range(0, clips['run'], clips['run'] // ENTRIES):
            pivot(scene, skin, start, side, clips['run'])
    (DEST / 'clips.json').write_text(
        json.dumps(
            dict(
                size=SIZE,
                angles=ANGLES,
                frames=clips,
                fps=scene.render.fps,
                pivot=PIVOT,
                entries=ENTRIES,
            )
        )
    )


if __name__ == '__main__':
    main()
