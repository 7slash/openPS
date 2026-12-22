# Concert grand · review model

Open [Concert-Grand.sc](Concert-Grand.sc) directly in SolidCraft. The piano faces negative Y. Dimensions are in millimetres. The music desk is a solid panel. The artwork is intentionally unbranded.

The SolidCraft file includes the case, split lid, 88 keys, plate, strings, tuning pins, damper heads, underframe and three double casters. The Blender studio adds surface profiles, small fittings, material finishes and lighting. The USDZ is a portable open pose with simpler materials for independent inspection. The [checks](CHECKS.md) describe what was measured.

## Rebuilding

Run from the repository root with Python 3, SolidCraft and Blender installed. These steps only write to target and dist. No network access or image assets are needed. Set SOLIDCRAFT_CLI to override the default macOS executable. Set NO_GPU=1 for CPU rendering.

```sh
sh art/cfx/build.sh
cp target/cfx/piano6.sc dist/cfx/Concert-Grand.sc
SAVE_STUDIO=1 sh art/cfx/render.sh 6 hero,high,detail 2232 40
sh art/cfx/render.sh 6 side,player,cover,back,strings,lyre,profile,touch,castor 1728 28
sh art/cfx/render.sh 6 harp 1536 30
sh art/cfx/render.sh 6 underframe 1590 24
CONCERT=1 TAG=recital- sh art/cfx/render.sh 6 concert,keys,nocturne 1992 32
blender -b --factory-startup dist/cfx/Concert-Grand.blend --python-exit-code 1 -P art/cfx/portable.py
python3 art/cfx/gallery.py
```

Open dist/cfx/Gallery.html locally and use the arrow keys to review angles. The instrument in the app is unchanged. The experimental open, half and shut camera names generate separate preview files with projection data in dist/cfx.

Stage 6 is the complete assembly. The CAD command generator records a full interference audit. The studio reads the SolidCraft OBJ export and reconstructs wires and tuning hardware from the same scale coordinates. The plate plan and string detail views hide the lid, prop and desk. The underframe view removes the floor. The closed view folds out the front leaf and stows the desk. The portable scene contains the instrument alone. Reopening the USDZ after export checks object count, materials and overall bounds.
