"""Run in the saved studio to check the evaluated meshes, including modifiers."""
import json
from pathlib import Path

import bpy
from mathutils.bvhtree import BVHTree

work = Path("target/cfx2")
graph = bpy.context.evaluated_depsgraph_get()
layout = json.loads((work / "layout.json").read_text())
pins = json.loads((work / "strings.json").read_text())["pins"]


def check_openings(name, centres):
    obj = bpy.data.objects[name]
    assert not obj.hide_render
    tree = BVHTree.FromObject(obj, graph)
    for x, y, *_ in centres:
        p = (x * .001, y * .001, 1)
        assert tree.ray_cast(p, (0, 0, -1), .3)[0] is None, (name, x, y)
    print(name, len(centres), "unobstructed centres")
    return tree


check_openings("Pin_field", pins)
check_openings("Hitch_table", layout["table_drills"])
check_openings("Bell_casting", layout["bell_drills"] + layout["bass_drills"])
seats = [((u - 294 + .0103 * (940 - v)) * 1600 / 550, (990 - v) * 2750 / 979)
         for u, v in layout["seats"][:-1]]
frame = check_openings("Continuous cast plate web", seats)

# Probe across the shoulders, independent of the equations used to loft them.
# These fixed coordinates are millimetres in the surveyed assembly.
def elevation(x, y):
    p = (x * .001, y * .001, 1)
    hit = frame.ray_cast(p, (0, 0, -1), .3)[0]
    assert hit is not None, p
    return hit.z * 1000


def hollow(y, centre, span):
    left, middle, right = [elevation(centre + dx, y) for dx in (-span, 0, span)]
    print(f"Section at y={y} mm: {left:.2f}, {middle:.2f}, {right:.2f}")
    return min(left, right) - middle


assert abs(hollow(450, -356.5, 17)) < 1
assert hollow(359, -364, 32) > 48
assert hollow(292, -369, 47) > 5
