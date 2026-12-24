#!/bin/sh
# Opens the game on a virtual X server and checks that it draws and keeps running.
# Usage: x11-smoke.sh DEPTH COMMAND...   (needs Xvfb)
set -eu
depth=$1
shift
dir=$(mktemp -d)
display=":$((90 + depth))"
Xvfb "$display" -screen 0 "1024x768x$depth" -fbdir "$dir" >/dev/null 2>&1 &
xvfb=$!
game=
trap 'kill $game $xvfb 2>/dev/null || true; wait; rm -rf "$dir"' EXIT
sleep 3
cp "$dir/Xvfb_screen0" "$dir/empty"
DISPLAY=$display "$@" &
game=$!
sleep 8
kill -0 "$game" 2>/dev/null || { echo "FAIL: the game stopped at depth $depth" >&2; exit 1; }
if cmp -s "$dir/Xvfb_screen0" "$dir/empty"; then
    echo "FAIL: nothing was drawn at depth $depth" >&2
    exit 1
fi
echo "OK: the game draws and keeps running at depth $depth"
