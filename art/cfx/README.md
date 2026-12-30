# Concert grand · casting study

Open [Concert-Grand.sc](Concert-Grand.sc) in SolidCraft for the editable assembly. All dimensions are in millimetres and the player sits at negative Y. The case has a full-length curved rim, split lid, 88 keys, solid crowned music desk, plate, strings, pins, damper heads, pedal lyre and double casters. The polished fallboard, the plate and the rim have no lettering or logos. The saved `.sc` assembly and the published 3D files are older and still contain the previous ten fallboard letters.

For the finished surfaces, use the Blender scene. It reads the exported solids, rounds the casting sections, reconstructs string and tuning hardware from the same coordinates, and adds procedural wood, lacquer, metal and key surfaces. The saved scene opens on the studio camera. The three USDZ files carry simpler materials for portable inspection. The plate study removes the lid, prop assembly and music desk. Bare-Casting.usdz isolates the frame in neutral gray. The review commands below leave the application assets alone.

## Rebuild the review

Without SolidCraft, `python3 art/cfx/grand.py 8` and `python3 art/cfx/solids.py 8` make the same solids with the `manifold3d` Python package. Then, Blender or its `bpy` package can render the scene.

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
blender -b --factory-startup dist/cfx2/Concert-Grand.blend --python-exit-code 1 -P art/cfx/check_casting.py
for mode in 0 1 2; do
  PLATE_STUDY=$mode blender -b --factory-startup dist/cfx2/Concert-Grand.blend --python-exit-code 1 -P art/cfx/portable.py
done
python3 art/cfx/gallery.py
python3 art/cfx/package.py
```

Open Gallery.html locally. Arrow keys cycle between views and a click expands a render. Keep the PNGs beside the HTML when moving the folder. The review archive includes all views and the four model files.

The overhead and casting studies remove the lid and desk. The elevated front view removes just the music desk. The closed view folds the front leaf forward and stows the prop and desk. The underside camera removes the floor and adds a work light, so render it last in a batch. See [checks and limitations](CHECKS.md) and the [reference log](../../docs/research.md).


## Inspecting the casting

For a quick check after a stage 8 build, these commands make small inspection views. Run the underside last because it adds a work light and removes the shadow plane.

```sh
SAVE_STUDIO=1 TAG=check-corner- sh art/cfx/render.sh 8 window,crest 970 8
FOUNDRY=1 TAG=survey- sh art/cfx/render.sh 8 iron,plate,claw,window,crest,below 940 7
```

The survey grid in drawing.py defines the outline and the section equations. interior.py samples those sections for SolidCraft. shoes.py uses the same sections for the rolled upper frame, splits the crown at the root of the bass foot, and cuts the five fixing holes. bell.py brings the braces down onto the bell. The rear fork is open at the rim. The eight bass hitches seat in a pocket cut into the lower bell. Use `window` to inspect the layout from above and `crest` to check the root profiles from the side. The lists of pin and hitch locations drive both the bores and the hardware. check_casting.py checks the evaluated surfaces in the saved scene.

## Live models

[bake.py](bake.py) computes the light of all four pianos and writes `models/*.scene`. It needs Blender, but not SolidCraft. For each piano, make the solids first. `MAKE` is `yamaha`, `steinway`, `fazioli` or `bosendorfer`.

```sh
MAKE=steinway python3 art/cfx/grand.py 8
MAKE=steinway python3 art/cfx/solids.py 8
python3 art/cfx/bake.py /path/to/blender 64 steinway
```

If the memory of the graphics card is too small for a view, set `NO_GPU=1`. The logs go to `target/cfx2/logs`.

[makes.py](makes.py) holds the dimensions and colors of the pianos. [reshape.py](reshape.py) moves the finished surfaces to the outer dimensions of each one. [live.py](live.py) exports what each camera sees, with the light at each vertex. [visible.rs](visible.rs) removes hidden surfaces, [thin.py](thin.py) merges details below one pixel, and [pack.py](pack.py) writes the file. [scene.rs](../../src/live/scene.rs) reads it.

The action view shows the keyboard and action as one assembly: beech key frame with green felt, key levers with balance blocks, an aluminium rail on cast brackets, and the hammers in four sections. Its case is 9% narrower than the piano. [squeeze.py](squeeze.py) moves the front ends of its strings, so that the levers run almost straight from the keys to the hammers.

The damper heads in [stringwork.py](stringwork.py) have a lacquered top with a flat middle that slopes down to both ends. Below each end is a red cloth and a block of white felt with wedges between the strings.

The iron plate and the spruce soundboard are lighter than in the first renders. The colors are in [studio.py](studio.py).
