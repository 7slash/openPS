#!/bin/sh
# Build the six application portraits from the stage 8 CAD export.
set -eu
TAG=live- sh art/cfx/render.sh 8 open,half,shut 2080 36
TAG=live- sh art/cfx/render.sh 8 front-open,front-half,front-shut 1560 32
for view in open half shut front-open front-half front-shut; do
    cp "dist/cfx2/live-$view.png" "macos/grand/$view.png"
    cp "dist/cfx2/live-$view.marks" "macos/grand/$view.marks"
done
cargo test --offline --bin openps mac::grand
