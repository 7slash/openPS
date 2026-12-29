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

## Application portraits

After building stage 8, run `sh art/cfx/app.sh` to refresh the checked-in assets for openPS. The instrument views hide the desk to expose the wire courses. With the lid shut the shelf rests behind the rail to cover the gap above the keys. The straight-on portrait has extra height. The toolbars frame the keyboard at the default window size and more of the instrument is visible in taller windows. The fallboard has a glossy black finish separate from the satin music desk.

Each portrait renders in its own Blender process. The Front set uses narrow reflection cards at the cheeks, slip and lower rails. They leave the existing lacquer finish intact. Both angles render 4160 pixels wide with up to 512 samples per pixel, an adaptive threshold of 0.004 and at least 64 samples before adaptation. High-quality denoising uses albedo and normal guides with accurate prefiltering. The full set can take hours. The current tile and sample counts are in `target/cfx2/blender-live-.log`.

[views.py](views.py) projects the lit surfaces using the pose and camera of each PNG. It traces visibility along each actual wire, including the short sections at the tuning and hitch pins. A ray must hit that piece of wire first. Crossings and obstructions can split it into several visible spans. In Front, the same key outlines drive the highlights and mouse input, including the narrow parts of the naturals between the raised sharps. Side highlights the exposed ends.

The binary `.marks` format starts with `OPS2`, then 88 records from A0 to C8. Each record has a one-byte vertex count, then the key and reflected key outlines, both with that many points. A one-byte wire count follows. Each of the one to three wires has a 16-bit span count and that many triples of start point, end point and projected diameter. A hidden wire has a count of zero. Coordinates and diameters are unsigned little-endian 16-bit fractions. Points are relative to the image width and height from the upper left. Diameters are relative to the width. Regenerate both files together whenever a camera, key profile or wire path changes.

To check the packed coordinates against the stage 8 meshes without rendering the portraits again, run the following from the project root. Use the same Blender version and worker count as the render.

```sh
CHECK_MARKS=1 blender -b --factory-startup -t 6 --python-exit-code 1 -P art/cfx/studio.py -- 8 front-open,front-half,front-shut,open,half,shut 4160 512
```

[check_marks.py](check_marks.py) samples a 3 × 3 grid on each key and on its reflection. The wider fronts and narrower backs of the Front naturals get separate grids. A reflected ray must reach the right key after bouncing off the fallboard. Each visible string span gets a midpoint test plus two further tests when longer than six pixels. At crossings even a hit on another wire of the same note fails the check.

The `.moves` files hold the outlines of the pedals and the direction in which each one moves. The app displaces these parts of the finished picture. After new portraits, run `python3 art/cfx/moves.py`. It needs numpy and OpenCV, but not Blender. Give it a folder name to write control pictures with the outlines.

On Windows, `render.bat` in the main folder renders the jobs in [jobs.txt](jobs.txt) with Blender and the graphics card. It needs neither SolidCraft nor a build, because [scene](scene) holds the exported model. The log goes to `dist/cfx2/render.log`.

[motion.py](motion.py) renders the frames of the moving lid, the hammers, the keys and the dampers. [reel.py](reel.py) packs them for the application:

```sh
MOTION=action NOISE=.014 blender -b --factory-startup -P art/cfx/studio.py -- 8 front-open 2080 26
MOTION=lid blender -b --factory-startup -P art/cfx/studio.py -- 8 front-open 1100 24
MOTION=lid blender -b --factory-startup -P art/cfx/studio.py -- 8 open 1100 24
MOTION=keys NOISE=.03 blender -b --factory-startup -P art/cfx/studio.py -- 8 front-open 2080 32
MOTION=keys NOISE=.03 blender -b --factory-startup -P art/cfx/studio.py -- 8 open 2080 32
MOTION=keys VIEW=action NOISE=.025 blender -b --factory-startup -P art/cfx/studio.py -- 8 front-open 2080 24
MOTION=pads NOISE=.02 blender -b --factory-startup -P art/cfx/studio.py -- 8 front-open,front-half 4160 48
MOTION=pads NOISE=.03 blender -b --factory-startup -P art/cfx/studio.py -- 8 open,half 4160 32
MOTION=pads VIEW=action NOISE=.02 blender -b --factory-startup -P art/cfx/studio.py -- 8 front-open 2080 28
python3 art/cfx/reel.py
```

The action view shows the keyboard and action as one assembly: beech key frame with green felt, key levers with balance blocks, an aluminium rail on cast brackets, and the hammers in four sections. Its case is 9% narrower than the piano. [squeeze.py](squeeze.py) moves the front ends of its strings, so that the levers run almost straight from the keys to the hammers.

The `action.reel` file holds the visible outlines of each hammer in every frame. The application shows each hammer from the frame that is closest to its position.

Keys and dampers overlap their neighbours in every view, so each one needs a picture in which the next ones stay at rest. `MOTION=keys` presses every third key at four depths, and then all keys. The `.keys` files hold what a pressed key shows, its lever or reflection, what it uncovers, and the space between two pressed keys. `MOTION=pads` renders the scene without damper heads, and then every third or eighth head on its own. The `.pads` files hold their outlines. The application stacks the heads from the far ones to the near ones.

The damper heads in [stringwork.py](stringwork.py) have a lacquered top with a flat middle that slopes down to both ends. Below each end is a red cloth and a block of white felt with wedges between the strings. After a change to them, render `MOTION=pads` again.

The iron plate and the spruce soundboard are lighter than in the first renders. The colors in [studio.py](studio.py) are already changed. The shipped pictures have the same tint, applied in linear light through a mask of the two materials.
