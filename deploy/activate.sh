#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Run over SSH from the existing installation, with its incoming directory.
set -eu
stage=${1:?}
case "$stage" in .tiempo.????????) ;; *) exit 2 ;; esac
case "$stage" in *[!A-Za-z0-9.]*) exit 2 ;; esac
exec 9<.
flock -n 9 || { echo "An update is already running." >&2; exit 1; }
test -d app && test ! -L app && test -f docker-compose.yml && test -d cache || {
    echo "Expected an existing installation with app, cache and docker-compose.yml." >&2
    exit 1
}
export PROXY_NETWORK=net
compose() { docker compose -p tiempo -f docker-compose.yml "$@" </dev/null; }
docker network inspect net >/dev/null
(
    cd "$stage"
    sha256sum -c SHA256SUMS
    test ! -e app/route.json
    chmod 755 app app/tiempo
    chmod -R a+rX app/assets
    compose config -q
    compose up --help | grep -q -- '--wait-timeout'
)

# Never mount the former app directory, which may contain a private journey.
backup=$(mktemp -d "$HOME/tiempo-backup.XXXXXXXX")
echo "Private backup saved in $backup"
if [ -f SHA256SUMS ]; then mv SHA256SUMS "$backup/"; fi
mv app "$backup/app"
if ! mv docker-compose.yml "$backup/docker-compose.yml"; then
    mv "$backup/app" app
    exit 1
fi
if ! mv "$stage/app" app || ! mv "$stage/docker-compose.yml" docker-compose.yml; then
    if [ -d app ]; then mv app "$stage/app"; fi
    mv "$backup/app" "$backup/docker-compose.yml" .
    exit 1
fi
mv "$stage/SHA256SUMS" .
rmdir "$stage"
if ! compose up -d --force-recreate --wait --wait-timeout 120 tiempo; then
    echo "Startup failed. Check docker compose -f docker-compose.yml ps." >&2
    echo "Private route left disabled. Backup in $backup" >&2
    exit 1
fi
compose ps tiempo
