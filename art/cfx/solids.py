"""Build the solids of grand.py without SolidCraft.

    python3 art/cfx/grand.py 8
    python3 art/cfx/solids.py 8

Reads the command list and writes the same .obj that the CAD export gives,
using manifold3d for the drilled holes. Only the commands that grand.py
uses are supported.
"""
import json
import sys
from math import cos, pi, sin
from pathlib import Path
import manifold3d as m3
import numpy as np

from makes import folder
out = folder('target/cfx2')
base = out / f'piano{sys.argv[1] if len(sys.argv) > 1 else 8}'
commands = json.loads(base.with_suffix('.json').read_text())['commands']
values = {}

def number(x):
    if isinstance(x, (int, float)):
        return float(x)
    for name, value in values.items():
        x = x.replace(name, str(value))
    return float(eval(x.replace('mm', '')))

def frame(plane, offset):
    if plane == 'XY':
        o, x, y = (0, 0, offset), (1, 0, 0), (0, 1, 0)
    elif plane == 'YZ':
        o, x, y = (offset, 0, 0), (0, 1, 0), (0, 0, 1)
    else:
        assert isinstance(plane, dict) and not offset, plane
        o, x, y = plane['origin'], plane['x_dir'], plane['y_dir']
    x, y = np.array(x, float), np.array(y, float)
    return np.column_stack([x, y, np.cross(x, y), np.array(o, float)])

def area(p):
    x, y = np.asarray(p).T
    return .5 * np.sum(x * np.roll(y, -1) - np.roll(x, -1) * y)

def axis_frame(o, d):
    d = np.array(d, float) / np.linalg.norm(d)
    u = np.cross(d, (0, 0, 1) if abs(d[2]) < .9 else (1, 0, 0))
    u /= np.linalg.norm(u)
    return np.column_stack([u, np.cross(d, u), d, np.array(o, float)])

def loft(sections):
    loops = []
    for place, contours in sections:
        p = np.array(contours[0])
        if area(p) < 0:
            p = p[::-1]
        loops.append(p @ place[:, :2].T + place[:, 3])
    n = len(loops[0])
    assert all(len(l) == n for l in loops)
    direction = loops[-1].mean(0) - loops[0].mean(0)
    flip = direction @ sections[0][0][:, 2] < 0
    faces = []
    # Triangulate the caps in the plane, since not every section is convex.
    first = m3.triangulate([np.array(sections[0][1][0])[::-1 if area(sections[0][1][0]) < 0 else 1]])
    last = m3.triangulate([np.array(sections[-1][1][0])[::-1 if area(sections[-1][1][0]) < 0 else 1]])
    k = (len(loops) - 1) * n
    faces += [(a, c, b) for a, b, c in first]
    faces += [(a + k, b + k, c + k) for a, b, c in last]
    for j in range(len(loops) - 1):
        for i in range(n):
            a, b = j * n + i, j * n + (i + 1) % n
            faces += [(a, b, b + n), (a, b + n, a + n)]
    faces = np.array(faces, np.uint32)
    if flip:
        faces = faces[:, ::-1]
    solid = m3.Manifold(m3.Mesh(np.vstack(loops).astype(np.float32), faces))
    assert solid.status() == m3.Error.NoError, solid.status()
    return solid

def circle(x, y, r):
    n = max(16, int(pi / np.arccos(max(.5, 1 - .16 / r))) + 1)
    return [(x + r * cos(2 * pi * i / n), y + r * sin(2 * pi * i / n)) for i in range(n)]

def outline(contours, first_is_outer):
    """The first drawn outline contains the others as holes. A sketch with
    circles alone is a set of separate drills."""
    turned = []
    for i, c in enumerate(contours):
        c = np.array(c)
        outer = i == 0 or not first_is_outer
        turned.append(c if (area(c) > 0) == outer else c[::-1])
    return m3.CrossSection(turned)

drawn = set()
sketches, solids, current = {}, {}, None
for step in commands:
    kind, p = step['command'], step['params']
    solid = None
    if kind == 'parameters.add':
        values[p['name']] = number(p['expression'])
    elif kind == 'sketch.create':
        current = sketches[p['name']] = (frame(p['plane'], number(p.get('offset', 0))), [])
    elif kind == 'sketch.line':
        drawn.add(list(sketches)[-1])
        current[1].append(p['points'])
    elif kind == 'sketch.circle.center':
        current[1].append(circle(*p['center'], p['radius']))
    elif kind == 'solid.box':
        size = [number(p[k]) for k in ('length', 'width', 'height')]
        solid = m3.Manifold.cube(size).translate([number(c) for c in p['corner']])
    elif kind in ('solid.cylinder', 'solid.cone'):
        r = p['radius']
        solid = m3.Manifold.cylinder(p['height'], r, p.get('top_radius', r), len(circle(0, 0, r)))
        solid = solid.transform(axis_frame(p['base'], p.get('axis', (0, 0, 1))))
    elif kind == 'solid.extrude':
        place, contours = sketches[p['sketch']]
        flat = outline(contours, p['sketch'] in drawn)
        solid = m3.Manifold.extrude(flat, number(p['distance'])).transform(place)
    elif kind == 'solid.loft':
        solid = loft([sketches[s['sketch']] for s in p['sections']])
    elif kind == 'file.export':
        wanted = p['bodies']
    if solid is None:
        continue
    if p['operation'] == 'cut':
        for name in p['targets']:
            solids[name] = solids[name] - solid
    else:
        solids[p['body_name']] = solid
with base.with_suffix('.obj').open('w') as f:
    first = 1
    for name in wanted:
        mesh = solids[name].to_mesh()
        assert len(mesh.tri_verts), name
        f.write(f'o {name}\n')
        f.writelines('v %.5f %.5f %.5f\n' % tuple(v[:3]) for v in mesh.vert_properties)
        f.writelines('f %d %d %d\n' % tuple(t + first) for t in mesh.tri_verts)
        first += len(mesh.vert_properties)
print('Wrote', len(wanted), 'solids')
