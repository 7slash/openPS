#!/bin/sh
set -eu
blender -b --factory-startup --log "render" --log-level info -t 6 --python-exit-code 1 -P art/cfx/studio.py -- "$@" >"target/cfx2/blender-${TAG:-main}.log" 2>&1 || { tail -28 "target/cfx2/blender-${TAG:-main}.log"; exit 1; }
grep -E 'Built|Saved|Time:|Error' "target/cfx2/blender-${TAG:-main}.log" | tail -18
