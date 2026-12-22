# Concert grand visual model

The [CFX specifications](https://usa.yamaha.com/musical-instruments/pianos/products/grand-pianos/cfx-02/specs.html) and [2022 design notes](https://www.yamaha.com/en/news_release/2022/22030201/) set the envelope and informed the shape. The geometry, interior layout and finishes are original visual estimates. No third-party artwork, textures, logos or downloaded models are used.

| Check | Target | Method |
|---|---|---|
| Keybed and rim width | 1600 mm ± 0.1 | SolidCraft measure |
| Case length | 2750 mm ± 0.1 | SolidCraft measure |
| Top of closed cover | 1030 mm ± 0.1 | 1006 mm hinge + 24 mm main cover |
| Key tops | 740 mm ± 0.1 | Key elevations |
| Keyboard | 52 light and 36 dark keys | Generated count and spacing |
| Whites | 23.5 mm pitch and 0.8 mm side gap | Key layout |
| Outer rim | 55 mm nominal | Offset profile |
| Hardware | 3 supports, 3 double casters, 3 pedals, 0 openings in desk | Part counts |
| Overlap | 0 unintended CAD interferences | inspect.interference |
| Rebuild | Vary keybed thickness 45 to 43 mm and restore | Inspect resulting bounds |
| CAD outlines | 0 free degrees of freedom | sketch.solve |
| Review build | 867 closed bodies, 171 fully constrained sketches, 0 interferences | SolidCraft rebuild and audit |

All coordinates are mm with the player at negative Y. These are display solids. The model is intended for visual review. Machining tolerances, the hidden action and structural performance are outside this study.
