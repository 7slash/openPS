#!/bin/sh
# Build the six application portraits from the stage 8 CAD export.
set -eu
# Free the render buffers between poses. The front rig also has its own
# reflection cards that must not appear in the side portraits.
views="front-open front-half front-shut open half shut"
for view in $views; do
    echo "Rendering $view"
    TAG=live- sh art/cfx/render.sh 8 "$view" 4160 512
    cp target/cfx2/blender-live-.log "target/cfx2/blender-live-$view.log"
done
for view in $views; do
    cp "dist/cfx2/live-$view.png" "macos/grand/$view.png"
    cp "dist/cfx2/live-$view.marks" "macos/grand/$view.marks"
done
python3 art/cfx/moves.py
cargo test --offline --bin openps host::grand
