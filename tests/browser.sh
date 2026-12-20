#!/bin/sh
set -eu
PHOTON=http://127.0.0.1:18182 VALHALLA=http://127.0.0.1:18182 PORT=18089 MODE=fixture target/debug/tiempo &
pid=$!
trap 'kill "$pid"' EXIT
sleep .5
curl -fsS http://127.0.0.1:18089/health/live
node tests/browser.cjs
