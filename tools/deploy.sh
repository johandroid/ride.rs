#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
set -eu
cd "$(dirname "$0")/.."
usage() {
    echo "Usage: sh tools/deploy.sh --prepare | user@host /absolute/path" >&2
    exit 2
}
if [ "$#" -eq 1 ] && [ "$1" = --prepare ]; then
    prepare=true
else
    [ "$#" -eq 2 ] || usage
    prepare=false
    host=$1
    dest=$2
    case "$host" in ''|-*|*[!a-zA-Z0-9.@_-]*) usage ;; esac
    case "$dest" in /|*[!a-zA-Z0-9_./-]*|*/../*|*/..|*/.) usage ;; /*) ;; *) usage ;; esac
fi
mkdir -p dist
out=$(mktemp -d dist/tiempo.XXXXXXXX)
docker build --platform linux/amd64 --target runtime-files --output "type=local,dest=$out" .
strip --strip-unneeded "$out/app/tiempo"
chmod 755 "$out/app" "$out/app/tiempo"
chmod -R a+rX "$out/app/assets"
cp deploy/docker-compose.yml "$out/"
(cd "$out" && sha256sum docker-compose.yml app/tiempo app/assets/* > SHA256SUMS)
echo "Prepared in $out"
if "$prepare"; then exit 0; fi

stage=.${out##*/}
ssh "$host" cd "$dest" '&&' mkdir -m 700 "$stage"
scp -r "$out/app" "$out/docker-compose.yml" "$out/SHA256SUMS" "$host:$dest/$stage/"
ssh "$host" cd "$dest" '&&' sh -s -- "$stage" < deploy/activate.sh
