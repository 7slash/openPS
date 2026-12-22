#!/bin/sh
set -eu
stage=${1:-8}
base=target/cfx2/piano$stage
python3 art/cfx/grand.py "$stage"
"${SOLIDCRAFT_CLI:-/Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli}" run "$base.json" --results --json-out "$base.audit" --save "$base.sc" --param-check strict --chord .22
python3 art/cfx/audit.py "$stage"
