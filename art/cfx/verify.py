"""Reopen the native drawing, check design targets, and try a thickness edit."""
import json
import math
import os
from pathlib import Path
import subprocess

root = Path("target/cfx2")
drawing = root / "piano8.sc"
cli = os.environ.get("SOLIDCRAFT_CLI", "/Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli")
layout = json.loads((root / "layout.json").read_text())


def measure(output, *args):
    result = root / output
    subprocess.run([cli, *args, "--in", drawing, "--json-out", result], check=True)
    return json.loads(result.read_text())


def bodies(output, *args):
    result = measure(output, "eval", *args)
    items = {b["name"]: b for b in result["bodies"]}
    assert len(items) == len(result["bodies"]) == 914
    assert all(b["closed"] and b["kernel"]["shells"] == 1 for b in items.values())
    return items


thin = bodies("adjusted.json", "--param", "KeybedThickness=43 mm")
model = bodies("restored.json")
for name in ("Keybed", "Bass_return", "Treble_return"):
    for parts, z in ((thin, 617), (model, 615)):
        box = parts[name]["bbox"]
        assert (box["min"][2], box["max"][2]) == (z, 660)
print("Both rebuilds have 914 closed solids. Keybed and returns 43 → 45 mm.")


def point(name, edge="min"):
    return model[name]["bbox"][edge]


def width(name):
    return point(name, "max")[0] - point(name)[0]


# The ten letters are seated on the front face of the fallboard.
letters = sorted(n for n in model if n.startswith("Inlay_"))
assert "".join(name[-1] for name in letters) == "SEVENSLASH"
assert abs(point(letters[0])[0] + point(letters[-1], "max")[0]) < .01
assert all(abs(point(n, "max")[1] - point("Fallboard")[1]) < .01 for n in letters)
assert all(point(a, "max")[0] < point(b)[0] for a,b in zip(letters, letters[1:]))
assert width("Bent_rim") == 1600 and point("Bent_rim", "max")[1] == 2750
assert point("Keybed")[1] == 0
for prefix, count in (("Natural_", 52), ("Sharp_", 36), ("Damper_", 68),
                      ("Wire_", 243), ("Pedal_rod_", 3)):
    assert sum(k.startswith(prefix) for k in model) == count, prefix
assert all("Pin_" + k[5:] in model for k in model if k.startswith("Wire_"))
span = point("Natural_108", "max")[0] - point("Natural_021")[0]
ratio = 100 * span / width("Keybed")
assert 80 <= ratio <= 81
for note, x in layout["keys"]:
    sharp = note % 12 in (1, 3, 6, 8, 10)
    key = ("Sharp_" if sharp else "Natural_") + f"{note:03d}"
    assert abs(point(key, "max")[2] - (752 if sharp else 740)) < .01
    assert abs(point(key)[0] + width(key) / 2 - x) < .02
print(f"Key span {span:.2f} mm · {ratio:.2f}% · 88 elevations and centres checked")
for index in range(3):
    pedal = f"Pedal_{index}"
    reach = point("Lyre_foot")[1] - point(pedal)[1]
    assert 115 <= reach <= 133 and width(pedal) < 35
    rod = f"Pedal_rod_{index}"
    assert abs(point(rod)[0] + width(rod) / 2 - 69 * (index - 1)) < .01
print(f"Pedals project {reach:g} mm · {width(pedal):.2f} mm wide · 69 mm centres")
desk = layout["desk"]
rise = max(z for x, z in desk) - max(z for x, z in desk if abs(x) >= 394)
assert 9 <= rise <= 16
assert model["Cast_frame"]["kernel"]["shells"] == 1
query = root / "openings.json"
query.write_text(json.dumps({"commands": [
    {"command": "inspect.holes", "params": {"body": name}}
    for name in ("Bell_casting", "Solid_music_desk", "Pin_field", "Hitch_table")
]}))
casting, desk, field, table = measure("openings.audit", "run", query, "--results")
assert len(desk["holes"]) == 0
holes = [h for h in casting["holes"] if h["diameter"] > 40]
assert len(holes) == 9
for i, (x, y, r) in enumerate(layout["ports"] + [layout["cup"]]):
    h = min(holes, key=lambda h: math.dist(h["center"][:2], [x, y]))
    holes.remove(h)
    assert math.dist(h["center"][:2], [x, y]) < .01
    assert abs(h["diameter"] - 2*r) < .01
    assert h["through"] == (i < 8) and h["depth"] == (42 if i < 8 else 18)
print(f"Plate has eight through openings and one recess. Solid desk rise {rise:g} mm.")

# Match each bore once. Counting alone would miss a displaced or doubled hole.
def check_bores(body, targets, depth):
    remaining = [h for h in body["holes"] if h["diameter"] < 40]
    assert len(remaining) == len(targets), (len(remaining), len(targets))
    for x, y, radius in targets:
        expected_depth = 31 if [x, y, radius] in layout["bass_drills"][:8] else depth
        centre = [x, y, 812 + expected_depth]
        hole = min(remaining, key=lambda h: math.dist(h["center"], centre))
        assert math.dist(hole["center"], centre) < .01, (hole, centre)
        assert hole["through"] and hole["depth"] == expected_depth
        assert abs(hole["diameter"] - radius * 2) < .01
        remaining.remove(hole)


def mounting_holes(name, radius):
    return [((u - 294 + .0103 * (940 - v)) * 1600 / 550, (990 - v) * 2750 / 979, radius)
            for u, v in layout[name]]


pins = json.loads((root / "strings.json").read_text())["pins"]
assert len(pins) == 243
assert len(layout["bell_drills"]) + len(layout["table_drills"]) == 198
check_bores(field, [(x, y, 4.05) for x, y, z in pins] + mounting_holes("seats", 5.2), 42)
assert len(layout["bass_drills"]) == 45
check_bores(casting, layout["bell_drills"] + layout["bass_drills"] + mounting_holes("studs", 4.65), 42)
check_bores(table, layout["table_drills"], 36)
for stem in layout["heels"]:
    name = stem["name"] + "_foot"
    assert abs(point(name)[1] - stem["front"]) < .01
    assert abs(point(name, "max")[1] - stem["y"]) < .01
    assert 854 <= point(name)[2] < 854.2
    assert 953 <= point(name, "max")[2] < 954
assert 129 < width("Bass_foot") < 132
assert point("Short_stay")[2] == 854 and point("Short_stay", "max")[2] == 916
print("243 tuning bores, 243 hitch holes and 22 fixing holes aligned. Four curved returns and the short stay checked.")
