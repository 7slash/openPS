"""Pack the frames of motion.py for the application.

    python3 art/cfx/reel.py

Cleans each PNG in dist/cfx2 and writes the outlines of the parts in the action view to action.reel. It
needs numpy and Pillow.
"""
import json
import struct
from pathlib import Path
import numpy as np
from PIL import Image

root = Path(__file__).resolve().parents[2]
source = root / 'dist/cfx2'
target = root / 'macos/grand'

def pack(name):
    """Full color. A palette would leave steps in the soft reflections."""
    image = np.array(Image.open(source / f'{name}.png').convert('RGBA'))
    image[image[..., 3] == 0] = 0
    Image.fromarray(image).save(target / f'{name}.png', optimize=True)

def outlines():
    data = json.loads((source / 'action.json').read_text())
    w, h = data['size']
    out = bytearray(b'OPR5')
    def shape(points):
        if points:
            p = np.array(points)
            p = np.clip(p / (w, h), 0, 1)
        else:
            p = []
        out.append(len(p))
        for x, y in p:
            out.extend(struct.pack('<HH', round(65535 * float(x)), round(65535 * float(y))))
    notes = data['notes']
    steps = len(notes[0]['head'])
    out.append(steps)
    for note in notes:
        for k in range(steps):
            shape(note['shank'][k])
            shape(note['head'][k])
    (target / 'action.reel').write_bytes(out)
    return steps

def crop(data, picture):
    """The renderer can place the edges of a crop one row lower."""
    x0, y0, x1, y1 = data['band']
    more = len(picture) - (y1 - y0)
    return x0, y0 - min(more, 0), x1, y1 + max(more, 0)

def keys(view):
    """The bands with pressed keys below each other, and their outlines."""
    data = json.loads((source / f'keys-{view}.json').read_text())
    w, h = data['size']
    bands = [np.array(Image.open(source / f'keys-{view}-{k}-{p}.png').convert('RGB'))
             for k in range(1, data['depth'] + 1) for p in range(data['phases'] + 1)]
    x0, y0, x1, y1 = crop(data, bands[0])
    Image.fromarray(np.vstack(bands)).save(target / f'{view}-keys.png', optimize=True)
    out = bytearray(b'OPK1')
    out += bytes([data['depth'], data['phases']])
    place = (x0 / w, y0 / h, (x1 - x0) / w, (y1 - y0) / h)
    out.extend(struct.pack('<HHHH', *(round(65535 * v) for v in place)))
    for note in data['notes']:
        for step in note:
            for part in (step['key'], step['other'], step['gaps'], *step['pairs']):
                out.append(len(part))
                for shape in part:
                    out.append(len(shape))
                    for x, y in shape:
                        out.extend(struct.pack('<HH', round(65535 * min(max((x0 + x) / w, 0), 1)),
                                               round(65535 * min(max((y0 + y) / h, 0), 1))))
    (target / f'{view}.keys').write_bytes(out)

def pads(view):
    """One picture with the bands of motion.py below each other, and the
    outline and travel of each damper head in it."""
    data = json.loads((source / f'pads-{view}.json').read_text())
    w, h = data['size']
    bands = [np.array(Image.open(source / f'pads-{view}-{b}.png').convert('RGBA'))
             for b in range(data['groups'] + 1)]
    x0, y0, x1, y1 = crop(data, bands[0])
    Image.fromarray(np.vstack(bands)).save(target / f'{view}-pads.png', optimize=True)
    out = bytearray(b'OPD1')
    out.append(data['groups'])
    # The camera at the side sees all heads from the treble.
    out.append(int(view == 'action' or view.startswith('front')))
    def point(x, y):
        out.extend(struct.pack('<HH', round(65535 * min(max((x0 + x) / w, 0), 1)),
                               round(65535 * min(max((y0 + y) / h, 0), 1))))
    out.extend(struct.pack('<HHHH', *(round(65535 * v) for v in (x0 / w, y0 / h, (x1 - x0) / w, (y1 - y0) / h))))
    for shape, (dx, dy) in zip(data['heads'], data['shift']):
        out.append(len(shape))
        for p in shape:
            point(*p)
        out.extend(struct.pack('<hh', round(32767 * dx / w), round(32767 * dy / h)))
    out.extend(struct.pack('<H', len(data['covers'])))
    for shape in data['covers']:
        # The covers are cut into slices of 24 pixels. Let them overlap, so
        # that no hairline shows between two of them.
        left, right = min(p[0] for p in shape), max(p[0] for p in shape)
        shape = [(x - 3 * (x - left < 1.5 and x % 24 < .7) + 3 * (right - x < 1.5 and .4 < x % 24 < 1.4), y)
                 for x, y in shape]
        out.append(len(shape))
        for p in shape:
            point(*p)
    (target / f'{view}.pads').write_bytes(out)

if __name__ == '__main__':
    steps = outlines()
    for name in ['action-empty'] + [f'action-{k}' for k in range(steps)]:
        Image.open(source / f'{name}.png').convert('RGB').save(target / f'{name}.png', optimize=True)
    (target / 'action-empty.marks').write_bytes((source / 'action-open.marks').read_bytes())
    for side in ('front', 'side'):
        for path in sorted(source.glob(f'lid-{side}-*.png')):
            pack(path.stem)
    for view in ('open', 'half', 'front-open', 'front-half', 'action'):
        pads(view)
    for view in ('side', 'front', 'action'):
        keys(view)
