# Concert grand geometry checks

The [CFX specifications](https://uk.yamaha.com/en/musical-instruments/pianos/products/grand-pianos/cfx-02/specs.html) set the outer case dimensions. The player supplied both installed and isolated views of the casting. The survey in [drawing.py](drawing.py) scales the overhead landmarks by 1600/550 horizontally and 2750/979 vertically with a small linear correction for camera skew. All dimensions below are in mm. The photo-derived dimensions are estimates.

| Feature | Target | Stage 8 result |
|---|---|---|
| Rim and case | 1600 wide × 2750 deep | 1600 × 2750 excluding projecting hinges |
| Main lid closed | 1030 high | 1006 hinge elevation plus 24 panel |
| Keyboard share of front | 80.5% ± 0.5 percentage points | 1234.13 / 1534 = 80.45% |
| Natural keys | 52 keys, about 148 deep | 23.75 pitch, 0.87 side gap, 148.7 including lip, tops at 740 |
| Sharps | 36 keys, 12 above naturals | Lofted to 9.44 playing width at 752 |
| Fallboard | SEVENSLASH centred just above the keys | Ten separate brass outlines, 21.4 cap height, 0.68 projection, backs at Y = 177 |
| Upper frame | Continuous central crossing | One closed shell with two interior windows, a forked tail and two treble spurs |
| Rear fork | Open at the rim with a recessed shelf | Two rib roots seated 2.4 into the bell in the studio, eight bores 31 deep on a shelf 11 below the brow |
| Bell casting | Eight open ports and a recessed seat | Eight through 42, one blind 18, centres and diameters within 0.01 of layout |
| Front feet | Four sloped returns | Two holes in the bass foot, one in each smaller foot. The short stay terminates under the crossbar |
| Pin and hitch holes | One of each per wire | 243 tuning holes, 45 bass hitches, 69 hitches on the diagonal table, 129 on the bell |
| Mountings | Front and perimeter | Six front holes and sixteen in the bell |
| String courses | 88 notes | 243 wires and matching pins, 68 damper heads |
| Solid desk | 9–16 rise, no holes | 12 rise between shoulders and centre in panel coordinates, 0 holes |
| Pedals | 115–133 reach, 67–74 centres, under 35 wide | 128 projection, 69 at stems, 31.72 spoon width |
| Rebuild | Vary keybed thickness 45 → 43 → 45 | Keybed and both returns move together, bottom 615 → 617 → 615, top fixed at 660 |
| Native audit | No unconstrained sketches or overlaps | 914 closed solids, 374 fixed sketches, 0 interfering or unchecked pairs |

[Build instructions](README.md) run the SolidCraft solver, interference check and measurement pass. [verify.py](verify.py) reopens the actual drawing, checks two thickness values, measures the keys and pedals and asks the native kernel to classify holes. The 0.01 mm test verifies translation of the design coordinates into the CAD file. It does not measure agreement with a physical piano to that precision.

The studio uses additional cosmetic geometry including rolled edges, wires, hinge screws and tiny fittings. The contact audit applies to the native solids. The portable exporter checks the archive, reimports each USDZ, and compares mesh counts, materials and dimensions. This is an appearance study. Hidden action, manufacturing tolerances, loads and string scale would require a separate engineering design.

The finished upper frame has two windows and five through-bores. Its edges are checked for a closed surface and consistent winding. [The Blender check](check_casting.py) fires rays at each tuning and hitch position through its own evaluated plate mesh. With hardware absent all 486 rays and the five through the upper returns must clear. At Y = 359 the two shoulders measured 928.73 and 928.40 above the floor and the channel measured 869.55. This records the modeled relief at one station, not a measurement of an instrument.

At the rear, rays through the brow, shelf, eight pin positions and open space below the shelf must miss the upper frame. The sightline through the opening must also miss the lower bell. Two upward rays locate the underside of each rib at its root. The slight penetration into the bell is intentional in the studio surface. In the native assembly the abutments meet the bell at a shared face.
