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
    assert len(items) == len(result["bodies"]) == 902
    assert all(b["closed"] and b["kernel"]["shells"] == 1 for b in items.values())
    return items


thin = bodies("adjusted.json", "--param", "KeybedThickness=43 mm")
model = bodies("restored.json")
for name in ("Keybed", "Bass_return", "Treble_return"):
    for parts, z in ((thin, 617), (model, 615)):
        box = parts[name]["bbox"]
        assert (box["min"][2], box["max"][2]) == (z, 660)
print("Both rebuilds have 902 closed solids. Keybed and returns 43 → 45 mm.")


def point(name, edge="min"):
    return model[name]["bbox"][edge]


def width(name):
    return point(name, "max")[0] - point(name)[0]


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
    for name in ("Bell_casting", "Solid_music_desk")
]}))
casting, desk = measure("openings.audit", "run", query, "--results")
assert len(casting["holes"]) == 9 and len(desk["holes"]) == 0
holes = {h["source_feature"]["name"]: h for h in casting["holes"]}
for i, (x, y, r) in enumerate(layout["ports"] + [layout["cup"]]):
    h = holes[f"Port_{i+1}" if i < 8 else "Cup_recess"]
    assert math.dist(h["center"][:2], [x, y]) < .01
    assert abs(h["diameter"] - 2*r) < .01
    assert h["through"] == (i < 8) and h["depth"] == (42 if i < 8 else 18)
print(f"Plate has eight through openings and one recess. Solid desk rise {rise:g} mm.")
