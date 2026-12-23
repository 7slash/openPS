"""Run in the saved studio to check the evaluated meshes, including modifiers."""
import json
from pathlib import Path

import bpy
from mathutils.bvhtree import BVHTree

work = Path("target/cfx2")
graph = bpy.context.evaluated_depsgraph_get()
layout = json.loads((work / "layout.json").read_text())
pins = json.loads((work / "strings.json").read_text())["pins"]


def check_plate_faces(name):
    # A ray through a folded cap can still hit an upward-facing triangle.
    # Check the actual tessellation used for shading, including the bevel.
    data = bpy.data.objects[name].evaluated_get(graph).data
    data.calc_loop_triangles()
    top = max(v.co.z for v in data.vertices)
    bottom = min(v.co.z for v in data.vertices)
    for t in data.loop_triangles:
        if t.normal.z < -.999:
            assert any(data.vertices[i].co.z < top - 1e-6 for i in t.vertices), (name, "top", t.center)
        elif t.normal.z > .999:
            assert any(data.vertices[i].co.z > bottom + 1e-6 for i in t.vertices), (name, "bottom", t.center)


def check_openings(name, centres):
    obj = bpy.data.objects[name]
    assert not obj.hide_render
    tree = BVHTree.FromObject(obj, graph)
    for x, y, *_ in centres:
        p = (x * .001, y * .001, 1)
        assert tree.ray_cast(p, (0, 0, -1), .3)[0] is None, (name, x, y)
    print(name, len(centres), "unobstructed centres")
    return tree


for plate in ("Bell_casting", "Pin_field", "Hitch_table"):
    check_plate_faces(plate)

check_openings("Pin_field", pins)
check_openings("Hitch_table", layout["table_drills"])
bell = check_openings("Bell_casting", layout["bell_drills"] + layout["bass_drills"])
seats = [((u - 294 + .0103 * (940 - v)) * 1600 / 550, (990 - v) * 2750 / 979)
         for u, v in layout["seats"][:-1]]
frame = check_openings("Continuous cast plate web", seats)

# Probe across the shoulders, independent of the equations used to loft them.
# These fixed coordinates are millimetres in the surveyed assembly.
def elevation(x, y, tree=frame):
    p = (x * .001, y * .001, 1)
    hit = tree.ray_cast(p, (0, 0, -1), .3)[0]
    assert hit is not None, p
    return hit.z * 1000


def hollow(y, centre, span):
    left, middle, right = [elevation(centre + dx, y) for dx in (-span, 0, span)]
    print(f"Section at y={y} mm: {left:.2f}, {middle:.2f}, {right:.2f}")
    return min(left, right) - middle


assert abs(hollow(450, -356.5, 17)) < 1
assert hollow(359, -364, 32) > 48
assert hollow(292, -369, 47) > 5

# The old raised cap spanned the flange. Check the exposed brow, the lower
# hitch shelf and the opening separately so a cap cannot bridge them again.
brow = (-494.4, 2606.7)
shelf = (-495.2, 2533.7)
window = (-496.3, 2432.6)
for x, y in (brow, shelf, window, *[p[:2] for p in layout["bass_drills"][:8]]):
    assert frame.ray_cast((x * .001, y * .001, 1), (0, 0, -1), .3)[0] is None
assert bell.ray_cast((window[0] * .001, window[1] * .001, 1), (0, 0, -1), .3)[0] is None
assert abs(elevation(*brow, bell) - elevation(*shelf, bell) - 11) < .1

# Both roots must enter the bell, with their crests above the bell surface.
for x, y in ((-626.1, 2533.7), (-372.2, 2606.7)):
    underside = frame.ray_cast((x * .001, y * .001, .76), (0, 0, 1), .24)[0]
    assert underside is not None
    surface = elevation(x, y, bell)
    depth = surface - underside.z * 1000
    assert 1 < depth < 4 and elevation(x, y) > surface + 20
    print(f"Rear rib at x={x} enters the bell by {depth:.2f} mm")
