# SPDX-License-Identifier: GPL-3.0-or-later
"""Measure toe contact on the evaluated Blender armature, independent of the gait curves."""

from __future__ import annotations

import json
from pathlib import Path

import bpy
from mathutils import Vector


def contact(points: list[Vector]) -> tuple[int, float]:
    floor = min(p.z for p in points)
    # A toe lifting less than a tenth of a millimetre is still in contact.
    planted = [
        (a, b)
        for a, b in zip(points, points[1:] + points[:1], strict=True)
        if max(a.z, b.z) < floor + 0.0001
    ]
    if not planted or max(p.z for p in points) - floor < 0.02:
        raise ValueError('Expected both ground contact and toe clearance')
    speeds = [b.y - a.y for a, b in planted]
    if min(speeds) <= 0 or min(speeds) < 0.95 * max(speeds):
        raise ValueError(
            f'Changing support velocity: {min(speeds)}..{max(speeds)}'
        )
    return len(planted), sum(speeds) / len(speeds)


def main() -> None:
    path = Path(__file__).resolve().parents[1] / 'target' / 'kit' / 'kit.blend'
    bpy.ops.wm.open_mainfile(filepath=str(path), load_ui=False)
    scene = bpy.context.scene
    bones = bpy.data.objects['Kit'].pose.bones
    tracks: dict[str, list[Vector]] = {
        f'DEF-{end}_toe.{s}': [] for end in 'fr' for s in 'LR'
    }
    for frame in range(1, json.loads(scene['clips'])['run'] + 1):
        scene.frame_set(frame)
        for name, points in tracks.items():
            points.append(bones[name].head.copy())
    speeds = []
    for name, points in tracks.items():
        n, speed = contact(points)
        print(name, n, 'contact intervals', round(speed * 1000, 3), 'mm/frame')
        speeds.append(speed)
    if min(speeds) < 0.99 * max(speeds):
        raise ValueError('Paws disagree about ground speed')


if __name__ == '__main__':
    main()
