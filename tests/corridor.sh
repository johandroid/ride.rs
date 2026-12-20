#!/bin/sh
set -eu
OPEN_METEO_CORRIDOR=personal PRIVATE_INSTANCE=1 MODE=regional PORT=18088 LOCAL_TRIP=private-trip/route.json target/debug/tiempo &
pid=$!
trap 'kill "$pid"' EXIT
sleep 3
node tests/corridor.cjs
