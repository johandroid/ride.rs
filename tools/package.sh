#!/bin/sh
# Build on an amd64 workstation. Only the resulting public archive goes to the host.
set -eu
cd "$(dirname "$0")/.."
root=$PWD
engine=${ENGINE:-docker}
[ "$#" -eq 0 ] || { echo "Public package does not accept a route"; exit 1; }
name=ride-rs-on-the-storm-linux-amd64
mkdir -p dist
work=$(mktemp -d "$PWD/dist/.release.XXXXXXXX")
container=
cleanup() {
  if [ -n "$container" ]; then "$engine" rm "$container" >/dev/null; fi
  # Only the temporary directory created by this invocation.
  rm -rf -- "${work:?}"
}
trap cleanup EXIT
out=$work/$name
install -d -m 700 "$out"
install -d -m 755 "$out/app" "$out/cache"

# Build from the same public files that recipients receive. Never archive the
# whole working tree, .env, a local journey, credentials or runtime databases.
git ls-files -z -- .dockerignore .env.example .gitignore Cargo.toml Cargo.lock Dockerfile \
  LICENSE LICENSES.md README.md SECURITY.md SOURCE_REGISTER.md PROGRESS.md \
  SPEC.md ARCHITECTURE.md DESIGN_SYSTEM.md UX_ACCEPTANCE.md MCP_RTK.md \
  AGENTS.md agents.md CLAUDE.md cloud.md compose.yaml compose.proxy.yaml compose.local.yaml \
  apps crates config docs deploy tests tools > "$work/files"
tar -czf "$out/source.tar.gz" --null -T "$work/files"
mkdir "$work/source"
tar -xzf "$out/source.tar.gz" -C "$work/source"
cd "$work/source"
"$engine" build --platform linux/amd64 --target distribution -t localhost/tiempo:release-builder .
container=$("$engine" create --platform linux/amd64 localhost/tiempo:release-builder /bin/true)
"$engine" cp "$container:/app/target/release/tiempo" "$out/app/"
"$engine" cp "$container:/app/target/release/assets" "$out/app/"
"$engine" cp "$container:/tmp/vendor.tar.gz" "$out/"
strip --strip-unneeded "$out/app/tiempo"
chmod 755 "$out/app/tiempo"
chmod -R a+rX "$out/app/assets"

cp deploy/docker-compose.yml deploy/README.md LICENSE LICENSES.md docs/dependencies.tsv "$out/"
cp apps/web/src/assets/LICENSE.txt "$out/MapLibre-LICENSE.txt"
(cd "$out" && sha256sum docker-compose.yml README.md LICENSE LICENSES.md MapLibre-LICENSE.txt \
  dependencies.tsv source.tar.gz vendor.tar.gz app/tiempo app/assets/* > SHA256SUMS)
cd "$root"
tar -C "$work" -czf "$work/$name.tar.gz" "$name"
chmod 600 "$work/$name.tar.gz"
mv "$work/$name.tar.gz" "dist/$name.tar.gz"
echo "Public release: dist/$name.tar.gz"
