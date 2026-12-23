"""Check the packed player overlays against the evaluated studio, without rendering."""
from io import BytesIO


def check_marks(view):
    pose(view)
    graph = bpy.context.evaluated_depsgraph_get()
    camera = S.camera
    eye = camera.location
    basis = camera.matrix_world.to_3x3()
    frame = camera.data.view_frame(scene=S)
    left, right = min(p.x for p in frame), max(p.x for p in frame)
    bottom, top = min(p.y for p in frame), max(p.y for p in frame)

    # Work backwards from the quantized image coordinates that the player
    # actually reads. Its origin is top left, in contrast to the camera plane.
    def pick(uv, reflected=False):
        x = left + uv.x * (right - left)
        y = top - uv.y * (top - bottom)
        ray = (basis @ V((x, y, frame[0].z))).normalized()
        hit, p, normal, face, obj, _ = S.ray_cast(graph, eye, ray)
        assert hit, (view, uv)
        if reflected and not obj.name.startswith("Inlay_"):
            assert obj.name == "Fallboard", (view, uv, obj.name)
            ray = ray.reflect(normal)
            hit, _, _, face, obj, _ = S.ray_cast(graph, p + ray * .00005, ray)
            assert hit, (view, uv)
        return obj, face

    data = BytesIO((root/'macos/grand'/(view+'.marks')).read_bytes())
    assert data.read(4) == b'OPS2'

    def point():
        return V(struct.unpack('<HH', data.read(4))) / 65535

    def byte():
        return data.read(1)[0]

    wires = iter(scale['wires'])
    key_checks = 0
    checks = 0
    size = V((S.render.resolution_x, S.render.resolution_y))
    for midi in range(21, 109):
        vertices = byte()
        assert vertices in (4, 8)
        # Check both halves of each natural, including the narrower part
        # between raised sharps. Brass can cover a reflection on the board.
        sections = [(0, 1, 2, -1)]
        if vertices == 8:
            sections.append((6, 3, 4, 5))
        key_names = (f'Natural_{midi:03}', f'Lip_{midi:03}', f'Sharp_{midi:03}')
        for reflected in (False, True):
            outline = [point() for _ in range(vertices)]
            for a, b, c, d in sections:
                for depth in (.06, .5, .94):
                    u = outline[a].lerp(outline[d], depth)
                    v = outline[b].lerp(outline[c], depth)
                    for across in (.05, .5, .95):
                        obj, _ = pick(u.lerp(v, across), reflected)
                        key_checks += 1
                        if reflected and obj.name.startswith('Inlay_'):
                            continue
                        assert obj.name in key_names, (view, midi, reflected, depth, across, obj.name)
        for _ in range(byte()):
            name, *_, key = next(wires)
            assert key == midi - 21
            count, = struct.unpack('<H', data.read(2))
            if view.endswith('shut'):
                assert count == 0
            elif view.startswith('front-'):
                assert count > 0, (view, name)
            for _ in range(count):
                a, b = point(), point()
                diameter, = struct.unpack('<H', data.read(2))
                assert diameter > 0 and a != b
                for t in ((.18, .5, .82) if ((b - a) * size).length > 6 else (.5,)):
                    obj, index = pick(a.lerp(b, t))
                    assert wire_owner.get(obj, {}).get(index) == name, (view, name, t, obj.name)
                    checks += 1
    assert not data.read(1) and next(wires, None) is None
    print('Checked', view, key_checks, 'key and reflection probes and', checks, 'wire probes', flush=True)


for view in names:
    check_marks(view)
