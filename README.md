![A brass crab on a café racer outruns a thunderstorm above Barcelona](docs/banner.png)

# Ride.rs on the storm

[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-b94a21?logo=rust&logoColor=white)](Cargo.toml)
[![Topcoat 0.12.1](https://img.shields.io/badge/Topcoat-0.12.1-12695f)](apps/web/Cargo.toml)
[![Release build verified locally](https://img.shields.io/badge/build-release%20verified-24865a?logo=rust)](PROGRESS.md)
[![20 Rust tests passed locally](https://img.shields.io/badge/Rust%20tests-20%20passed-24865a)](PROGRESS.md)
[![Docker Compose](https://img.shields.io/badge/Docker-Compose-1769aa?logo=docker&logoColor=white)](#run-with-docker-compose)
[![GPL v3 or later](https://img.shields.io/badge/license-GPLv3%2B-67489d)](LICENSE)

It’s dry at 8. Will you still want the bike at 6?

Ride.rs compares the ride to work with the ride home. Pick a day, check the stretches where rain or gusts could catch you, then open a traffic camera before you leave. The bundled roads cover Terrassa to Barcelona, Spain. The build and test badges report the [last local checks](PROGRESS.md).

## Run with Docker Compose

Install Docker with the Compose plugin. Open a terminal in the folder containing `compose.yaml` and run

```sh
docker compose up --build -d
docker compose ps
```

Open **[http://localhost:8080](http://localhost:8080)**. The first build downloads the compiler and dependencies. One service, `tiempo`, serves the page, calculates the routes and manages a SQLite cache.

The default demo uses synthetic data. Try Monday at **07:00** for gusts, **13:00** for a breeze and **17:00** for **Rain Against the Machine**.

```sh
curl -fsS http://127.0.0.1:8080/health/live
curl -fsS http://127.0.0.1:8080/health/ready
```

Expect `ok` and `fixture`. Stop the service with `docker compose down`. This leaves the cache volume intact.

### Use the regional forecast

For personal, noncommercial use, create a file named `.env` next to `compose.yaml` or edit the existing one. See [.env.example](.env.example).

```dotenv
MODE=regional
OPEN_METEO_CORRIDOR=personal
```

Run `docker compose up -d` again. The readiness check should now return `regional`. Allow time for the first provider response, refresh the page and check the timestamps. A healthy server can still be waiting for weather data. To switch back, set `MODE=fixture` and run the same command.

The regional service needs outbound HTTPS access. It shares a forecast for eight public locations across all visitors. Check [Open-Meteo’s hosted service terms](https://open-meteo.com/en/terms) and the [data licenses](LICENSES.md) before sharing an installation.

![English demo showing the morning ride, the return window and a wind warning](docs/ride.png)

## No Country for Wet Men

**Read the two cards together.** The app compares departures every 30 minutes from 07:30 to 09:30 outbound and 16:00 to 20:00 on the return. Each card highlights its longest continuous run of favorable departures. The headline summarizes the day. The map follows the selected direction and hour.

- **Choose a day.** Open Week to compare today and the next seven dates. The best weekday combines the longest favorable windows in both directions. Missing data disqualifies a day. Weekends are for leisure. Public holidays count as weekdays.
- **Check a late return.** Today starts at the current hour. Future dates prioritize 06:00–19:00 on desktop. Use the arrows or swipe to see other hours. For a 01:00 ride home after dinner, choose the next date.
- **Check the route.** Choose A or B and click the map, drag a pin, move it with the keyboard or enter decimal `latitude, longitude`. The app calculates the two directions separately. Toggle weather, traffic and cameras. Camera links open on the official SCT site.
- **Pick a language.** Choose English, Spanish, Catalan, Danish, Portuguese or Finnish. You can also open `/?lang=en` or use `es`, `ca`, `da`, `pt` or `fi`. Traffic notices retain their original wording. Light and dark themes, animation pause and reduced motion are supported.

### Why can a 17:00 storm affect a 16:30 departure?

Each departure covers one hour of exposure. Leaving at 16:30 crosses two forecast intervals. The most serious condition on either interval anywhere along the route sets the warning. The highlighted location supplies the temperature and icon. Maximum rain, probability and gusts may come from different locations. The displayed probability is a local maximum, not the chance of getting wet over the whole trip.

The [rules](crates/domain/src/forecast.rs) consider storms, snow, ice risk, rain, wind, fog, cold and precipitation probability. They cannot measure road grip or guarantee a safe ride. Traffic reflects the latest SCT report even for future dates. Check current warnings before leaving. The map estimates where conditions may change and provides neither navigation nor an arrival time.

### Privacy and coverage

The example starts on a public road. Saving points is optional. The browser stores one pair in local storage for this site and profile. Forgetting the pair clears it. Restoring the example keeps saved points available. Avoid saving on shared devices.

The server receives the points temporarily by POST and computes the routes locally. The main planner sends only fixed public reference locations to the weather provider. SQLite holds shared forecast data. No accounts, trip history, email or notifications are required.

The graph covers 1.975–2.240° E and 41.365–41.590° N. Endpoints must snap to a road vertex within 200 m. A route may lack forecast coverage if a segment is more than 6 km from a reference location. Forecasts expire after 75 minutes. A gap means unknown conditions.

## Reverse proxy

Use a dedicated hostname and forward the entire site, including POST requests. The proxy handles ports 80 and 443. The application listens on HTTP **8080**.

| Proxy location | Start the app | Proxy upstream |
| --- | --- | --- |
| On the host | `docker compose up --build -d` | `http://127.0.0.1:8080` |
| On an existing Docker network | `docker compose -f compose.yaml -f compose.proxy.yaml up --build -d` | `http://tiempo:8080` |
| On the network used by the Linux package | `docker compose up -d` inside the extracted folder | `http://tiempo:8080` |

For a containerized proxy, set `PROXY_NETWORK` in `.env` to the name of its existing external network. The default is `net`. Use Compose with support for [!reset](https://docs.docker.com/reference/compose-file/merge/). The override removes the host port binding. Use both `-f` arguments for subsequent Compose commands.

In Nginx Proxy Manager use HTTP, hostname `tiempo`, port `8080`, WebSockets enabled and caching disabled. Configure TLS and restrict access. For Nginx, adapt [this example](deploy/nginx.conf.example) inside the `http` block. Set the hostname and upstream, integrate TLS and run `nginx -t` before reloading. The sample is HTTP only.

Before public access, review [security](SECURITY.md). Validate the host and origin, limit request rates and sizes, disable request body logging and avoid shared caches. Other containers on the same network can reach the app directly. The app has no authentication.

## Configuration and advanced tools

| Setting | Purpose |
| --- | --- |
| `HOST`, `PORT` | Native defaults are `127.0.0.1` and `8080`. Docker listens on all interfaces inside the container. |
| `CACHE_PATH` | Native default `tiempo.sqlite`, Compose volume `/data/weather.sqlite`, Linux package `/cache/weather.sqlite`. |
| `OPEN_METEO_PERSONAL_LAT_LON` | Optional single public point for the classic panel. The corridor takes precedence. A single point cannot support route advice. |
| `PHOTON`, `VALHALLA` | Optional private service URLs for classic address lookup and alternative routing. These services receive search text and coordinates respectively. |
| `PRIVATE_INSTANCE`, `LOCAL_TRIP` | Enable an existing private geometry only on an isolated instance. Every visitor there can see its endpoints. |

Open `/?view=classic` for the car comparison and advanced form. To load your own geometry there, supply `private-trip/route.json` with `km`, `line` (pairs of **longitude, latitude**) and `points` (position and label pairs). The private comparison uses two hourly intervals and a 120-hour horizon. Keep personal files out of Git. Never combine this configuration with the proxy override.

```sh
mkdir -p weather-cache
LOCAL_UID=$(id -u) LOCAL_GID=$(id -g) docker compose -f compose.yaml -f compose.local.yaml up --build -d
```

## Development

Use Rust 1.100.1, a C compiler and the [pinned Topcoat release](docs/TOPCOAT_REVISION.md). Rebundle the assets after rebuilding the binary.

```sh
cargo install topcoat-cli --locked --version 0.12.1
cargo build --locked
topcoat asset bundle --bin tiempo
MODE=fixture target/debug/tiempo
```

For a smaller compilation workload, set `CARGO_BUILD_JOBS=2` in your shell before running Cargo. The native process reads exported environment variables directly.

### Change the planner

| Change | Start here |
| --- | --- |
| Departure windows and exposure | [schedule.rs](apps/web/src/schedule.rs), then update labels and weekly scoring in [ride.rs](apps/web/src/ride.rs) |
| Risk thresholds | [Policy](crates/domain/src/lib.rs) and [forecast rules](crates/domain/src/forecast.rs). Files in `config/` are examples. |
| Language | Add a [Fluent catalog](apps/web/src/l10n), register it in [presentation.rs](apps/web/src/presentation.rs), update both menus and [offline messages](apps/web/src/assets/sw.js). |
| Illustration and motion | [nature.rs](apps/web/src/nature.rs) and [ride.css](apps/web/src/assets/ride.css) |
| Map and saved points | [map.js](apps/web/src/assets/map.js) and [browser.js](apps/web/src/assets/browser.js) |
| Provider or region | [weather.rs](apps/web/src/weather.rs), [traffic.rs](apps/web/src/traffic.rs) and [overlay.rs](apps/web/src/overlay.rs) |

To cover another region, update `PUBLIC` in [roads.rs](apps/web/src/roads.rs), the map center, place labels and bounds in both Python tools. Obtain a dated [OSM extract](https://download.geofabrik.de/europe/spain/cataluna.html). The following commands replace the bundled map and graph.

```sh
python3 -m venv .venv
.venv/bin/pip install 'osmium==4.4.0' 'shapely==2.2.*'
.venv/bin/python tools/osm_basemap.py /path/to/region.osm.pbf apps/web/src/assets/valles.json.gz
.venv/bin/python tools/roads.py /path/to/region.osm.pbf apps/web/roads.bin
```

Replace `PLACES`, the forecast cache key, coverage checks, traffic references and direction markers. Check provider limits, time zone, daylight estimates and daylight saving transitions. Rebuild, test both directions and record attribution in [SOURCE_REGISTER.md](SOURCE_REGISTER.md).

### Tests

```sh
cargo fmt --all -- --check
topcoat fmt --check apps crates
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
docker compose config -q
docker compose -f compose.yaml -f compose.proxy.yaml config -q
```

With the debug binary and assets built, install Node.js and Chromium, then run

```sh
QA_DIR=$(mktemp -d)
npm install --prefix "$QA_DIR" playwright axe-core
export NODE_PATH="$QA_DIR/node_modules"
export CHROMIUM="$(command -v chromium)"
sh tests/ride.sh
sh tests/browser.sh
```

The suites use loopback ports 18094, 18089 and 18182. The separate `tests/corridor.sh` needs a private route, a network connection and port 18088. See [the agent guide](agents.md) and [verification notes](PROGRESS.md).

## Update an existing server over SSH

Run from a Linux amd64 machine with Docker BuildKit, OpenSSH and binutils. The first command only prepares local files. The second builds and deploys. Replace the example SSH alias and absolute path with your own.

```sh
sh tools/deploy.sh --prepare
sh tools/deploy.sh my-server /srv/ride
```

The remote directory must contain `app/`, `cache/` and `docker-compose.yml` for the existing `tiempo` project on network `net`. The remote user needs write access, Docker Compose with `--wait-timeout`, `flock` and `sha256sum`. UID 1000 must be able to write the cache.

The script uploads the release binary, bundled assets, Compose file and checksums. It verifies them before replacing the running version, saves the old app and Compose file in a private backup under the remote user’s home and keeps the cache. Expect a brief interruption. An old private route stays in the backup. If startup fails, inspect `docker compose ps` and the logs before restoring anything.

## Distribution and license

From a Git checkout, `sh tools/package.sh` builds the [Linux amd64 distribution](deploy/README.md) from tracked files. Review what Git tracks before packaging. The archive includes checksums, application sources, Rust dependency sources and notices. Keep these with the executable when redistributing it.

Ride.rs on the storm is free software under the [GNU GPL v3 or later](LICENSE). You can run, study, modify and share it. The program comes without warranty. [Data and third-party terms](LICENSES.md) apply separately to OpenStreetMap, Open-Meteo, SCT and bundled libraries.
