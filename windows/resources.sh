#!/bin/sh
# Compile the icon, version and manifest once per linker family.
set -e
cd "$(dirname "$0")"
WINDRES=${WINDRES:-x86_64-w64-mingw32-windres}
"$WINDRES" openps.rc -O res -o openps.res
"$WINDRES" openps.rc -O coff -o openps.o
