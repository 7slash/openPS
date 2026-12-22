# Concert grand · second visual study

Open [Concert-Grand.sc](Concert-Grand.sc) in SolidCraft for the editable assembly. All dimensions are in millimetres and the player sits at negative Y. The case has a full-length curved rim, split lid, 88 keys, solid crowned music desk, plate, strings, pins, damper heads, pedal lyre and double casters. The case and plate are unbranded.

For the finished surfaces, use the Blender scene. It reads the exported solids, rounds the casting sections, reconstructs string and tuning hardware from the same coordinates, and adds procedural wood, lacquer, metal and key surfaces. The saved scene opens on the studio camera. The two USDZ files carry simpler materials for portable inspection. The plate study removes the lid, prop assembly and music desk. No application assets are changed.

## Rebuild the review

From the repository root, use Python 3, SolidCraft with its CLI, and Blender (tested with 5.3.1). No network, texture downloads or reference images are needed. Set SOLIDCRAFT_CLI to override the macOS executable and NO_GPU=1 to render on the CPU. Intermediate files go to target/cfx2 and review files to dist/cfx2.

```sh
sh art/cfx/build.sh 8
python3 art/cfx/verify.py
cp target/cfx2/piano8.sc dist/cfx2/Concert-Grand.sc
sh art/cfx/render.sh 8 hero,cap,throat 1944 32
RECITAL=1 TAG=print- sh art/cfx/render.sh 8 catalog,auditorium 1980 31
CONCERT=1 TAG=recital- sh art/cfx/render.sh 8 concert,keys,nocturne,rack 1680 24
TAG=other- sh art/cfx/render.sh 8 detail,player,lyre,pedals,side,back,cover,castor,underframe 1500 19
TAG=other- sh art/cfx/render.sh 8 hitch,high,strings 1740 24
SAVE_STUDIO=1 TAG=plan- sh art/cfx/render.sh 8 harp 1540 27
for mode in 0 1; do
  PLATE_STUDY=$mode blender -b --factory-startup dist/cfx2/Concert-Grand.blend --python-exit-code 1 -P art/cfx/portable.py
done
python3 art/cfx/gallery.py
python3 art/cfx/package.py
```

Open Gallery.html locally. Arrow keys cycle between views and a click expands a render. Keep the PNGs beside the HTML when moving the folder. The review archive includes all views and the four model files.

The overhead and casting studies remove the lid and desk. The elevated front view removes just the music desk. The closed view folds the front leaf forward and stows the prop and desk. The underside camera removes the floor and adds a work light, so render it last in a batch. See [checks and limitations](CHECKS.md) and the [reference log](../../docs/research.md).
