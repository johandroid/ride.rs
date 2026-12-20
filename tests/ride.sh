#!/bin/sh
set -eu
MODE=fixture PORT=18094 target/debug/tiempo &
pid=$!
trap 'kill "$pid"' EXIT
sleep .5
node tests/ride.cjs
