# Ride.rs on the storm for Linux amd64

Extract the release into a new directory. Docker Compose runs one service named `tiempo` behind your existing reverse proxy. The package uses the personal noncommercial regional forecast. No private route is required.

1. Choose a trusted external Docker network shared with the proxy. The default is `net`. For a different existing network set `PROXY_NETWORK` in `.env`.
2. Ensure UID and GID 1000 can write to `./cache`. Keep the executable and assets together. Leave old route files outside this directory.
3. From the extracted directory run

```sh
sha256sum -c SHA256SUMS
docker compose config -q
docker compose up -d
docker compose ps
```

Forward the whole site to `http://tiempo:8080`. Enable HTTPS and WebSockets. Disable proxy caching and body logging. Restrict access and rate-limit requests. The app has no authentication. Other containers on the same network can reach it. No host port is published.

Check `/health/live` for `ok` and `/health/ready` for `regional`. Check the displayed provider timestamps separately. The first run downloads Debian and retrieves weather and traffic data. To reset a damaged cache, stop the service and move the SQLite files aside together. Keep the writable directory.

For an upgrade, stop the old installation with `docker compose down`, keep a private backup and extract the complete new release. Preserve the previous version for rollback. Never expose a previous private route.

## Source and notices

Keep LICENSE, LICENSES.md, dependency notices and both source archives with the release. With Rust 1.100.1, a C compiler and Topcoat CLI 0.12.1 installed, rebuild offline with

```sh
mkdir source
tar -xzf source.tar.gz -C source
tar -xzf vendor.tar.gz -C source
cd source
cargo build --release --locked --offline
topcoat asset bundle --release --bin tiempo
```
