"""Outlines of the parts that move, for the application portraits.

Projects the pedals through the cameras in views.py
and writes one .moves file beside each PNG. It needs neither Blender nor
SolidCraft, only the finished portraits, numpy and OpenCV:

    python3 art/cfx/moves.py

The keys and the damper heads have pictures of their own. See MOTION=keys and
MOTION=pads in motion.py.
"""
import struct
from math import cos, sin, radians, hypot
from pathlib import Path
import numpy as np
import cv2

root = Path(__file__).resolve().parents[2]
space = {}
# The survey grid, the course layout and the pedal stations are plain Python.
def dist(a, b):
    return hypot(*(p - q for p, q in zip(a, b)))
space.update(dist=dist, hypot=hypot, cos=cos, sin=sin, radians=radians)
source = (root / 'art/cfx/grand.py').read_text()
start = source.index('def curve(')
exec(source[start:source.index('def offset(')], space)
exec((root / 'art/cfx/drawing.py').read_text(), space)
space.update(rod=lambda *a: None, slab=lambda *a: None)
finish = (root / 'art/cfx/finish.py').read_text()
exec(finish[:finish.index("(OUT/'strings.json')")], space)
lyre = (root / 'art/cfx/lyre.py').read_text()
exec(lyre[lyre.index('pedal_stations='):lyre.index('for i,x')], space)
stations = space['pedal_stations']

class Camera:
    """The same pinhole as camera() in studio.py, in millimetres."""
    def __init__(self, yaw, elev, d, target, span, size):
        a, b = radians(yaw), radians(elev)
        back = np.array([sin(a) * cos(b), -cos(a) * cos(b), sin(b)])
        self.eye = 1000 * (np.array(target) + back * d)
        self.forward = -back
        self.right = np.array([cos(a), sin(a), 0])
        self.up = np.cross(self.right, self.forward)
        self.zoom, (self.w, self.h) = d / span, size
    def __call__(self, p):
        q = np.asarray(p, float) - self.eye
        depth = q @ self.forward
        return np.array([self.w * (.5 + self.zoom * (q @ self.right) / depth),
                         self.h * .5 - self.w * self.zoom * (q @ self.up) / depth])

SWING = 15.     # pedal tips

def build(name):
    png = cv2.imread(str(root / f'macos/grand/{name}.png'), cv2.IMREAD_UNCHANGED)
    h, w = png.shape[:2]
    front = name.startswith('front-')
    cam = Camera(0, 36, 3.25, (0, .472, .842), 2.075, (w, h)) if front else \
        Camera(44, 19.8, 8.75, (-.116, 1.085, .66), 4.14, (w, h))
    out = bytearray(b'OPM4')
    def points(ps):
        for x, y in ps:
            assert 0 <= x < w and 0 <= y < h, (name, x, y)
            out.extend(struct.pack('<HH', round(65535 * x / w), round(65535 * y / h)))
    def vector(v):
        out.extend(struct.pack('<hh', round(32767 * v[0] / w), round(32767 * v[1] / h)))
    def patch(shape, still, moving, shift):
        """Displacement grows from zero on a line to `shift` at a point."""
        out.append(len(shape))
        points(shape); points(still); points([moving]); vector(shift)
    drawing = []
    for i, x in enumerate((-69, 0, 69)):
        # Widened slightly, to take the dark surroundings along.
        left, right = [], []
        for y, dx, z, r, v in stations:
            for side, q in ((left, -1), (right, 1)):
                side.append(cam((x + (i - 1) * dx + q * (r + 1.6), y - 1.5, z)))
        low = [cam((x + (i - 1) * 3 + t * 15, 132, 70)) for t in (-.6, 0, .6)]
        shape = cv2.convexHull(np.array(left[-6:] + right[-6:] + low, np.float32))[:, 0]
        # The narrow arm behind the spoon.
        arm = [left[2], right[2], right[-6], left[-6]]
        joint = np.vstack([arm, shape]).astype(np.float32)
        still = [left[2], right[2]]
        tip = np.array([x + (i - 1) * 3, 132, 74])
        move = cam(tip - (0, 0, SWING)) - cam(tip)
        hull = cv2.convexHull(joint)[:, 0]
        patch(hull, still, cam(tip), move)
        drawing.append(hull)
    (root / f'macos/grand/{name}.moves').write_bytes(out)
    print(name, len(out), 'bytes')
    return png, drawing

if __name__ == '__main__':
    import sys
    for name in ('open', 'half', 'shut', 'front-open', 'front-half', 'front-shut'):
        png, drawing = build(name)
        if len(sys.argv) > 1:
            view = png[:, :, :3].copy()
            for s in drawing:
                cv2.polylines(view, [np.round(s).astype(np.int32)], True, (0, 255, 0), 1)
            cv2.imwrite(f'{sys.argv[1]}/{name}-moves.png', view)
