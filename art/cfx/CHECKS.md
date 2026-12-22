# Concert grand geometry checks

The [CFX specifications](https://uk.yamaha.com/en/musical-instruments/pianos/products/grand-pianos/cfx-02/specs.html) set the outer case dimensions. The customer supplied the three visual references. The survey in [drawing.py](drawing.py) scales the overhead landmarks by 1600/550 horizontally and 2750/979 vertically with a small linear correction for camera skew. All dimensions below are in mm. The photo-derived dimensions are estimates.

| Feature | Target | Stage 8 result |
|---|---|---|
| Rim and case | 1600 wide × 2750 deep | 1600 × 2750 excluding projecting hinges |
| Main lid closed | 1030 high | 1006 hinge elevation plus 24 panel |
| Keyboard share of front | 80.5% ± 0.5 percentage points | 1234.13 / 1534 = 80.45% |
| Natural keys | 52 keys, about 148 deep | 23.75 pitch, 0.87 side gap, 148.7 including lip, tops at 740 |
| Sharps | 36 keys, 12 above naturals | Lofted to 9.44 playing width at 752 |
| Upper frame | Continuous central crossing | One closed shell with three interior windows and two treble spurs |
| Bell casting | Eight open ports and a recessed seat | Eight through 42, one blind 18, centres and diameters within 0.01 of layout |
| String courses | 88 notes | 243 wires and matching pins, 68 damper heads |
| Solid desk | 9–16 rise, no holes | 12 rise between shoulders and centre in panel coordinates, 0 holes |
| Pedals | 115–133 reach, 67–74 centres, under 35 wide | 128 projection, 69 at stems, 31.72 spoon width |
| Rebuild | Vary keybed thickness 45 → 43 → 45 | Keybed and both returns move together, bottom 615 → 617 → 615, top fixed at 660 |
| Native audit | No unconstrained sketches or overlaps | 902 closed solids, 307 fixed sketches, 0 interfering or unchecked pairs |

[Build instructions](README.md) run the SolidCraft solver, interference check and measurement pass. [verify.py](verify.py) reopens the actual drawing, checks two thickness values, measures the keys and pedals and asks the native kernel to classify holes. The 0.01 mm test verifies translation of the design coordinates into the CAD file. It does not measure agreement with a physical piano to that precision.

The studio uses additional cosmetic geometry including rolled edges, wires, hinge screws and tiny fittings. The contact audit applies to the native solids. The portable exporter checks the archive, reimports each USDZ, and compares mesh counts, materials and dimensions. This is an appearance study. Hidden action, manufacturing tolerances, loads and string scale would require a separate engineering design.
