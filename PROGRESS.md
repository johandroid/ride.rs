# Ride.rs on the storm · verification notes

The README badges summarize a local run. They do not poll a hosted CI service.

## Checks completed

- `cargo fmt --all -- --check` and `topcoat fmt --check apps crates` passed. Topcoat checked 25 files.
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` reported no issues. `cargo test --workspace --locked --offline` passed 20 tests.
- `cargo build --locked --offline` and `topcoat asset bundle --bin tiempo` built the debug application and assets. Both `sh tests/ride.sh` and `sh tests/browser.sh` passed in Chromium. They cover six locales, map layers, route selection, storage isolation, the offline page, motion controls and automated accessibility checks on selected screens.
- Docker Compose built the locked release, started one healthy service and served the new title. The readiness endpoint returned `fixture`. The test service and volume were removed.
- ShellCheck passed for the deployment scripts. The new parameterized SSH interface has not been run against a remote host.

## Design review

The desktop fixture puts both departure windows next to the map. The tree and moon make the weather easy to recognize. The new mobile wordmark fits at 360 px. The hourly risk strip uses shapes as well as color, and the language and week controls have larger targets.

The independent design review scored the previous desktop layout 28/40. The main concern was an outbound selection paired with a return headline. Next, distinguish the daily summary from the selected ride and explain why a 16:30 departure includes a 17:00 storm. Consider a shortcut from each trip card to its hourly forecast on phones, and move town labels away from map controls.

The Impeccable detector could not load its engine from cache. These findings come from manual review and Chromium checks. Automated axe checks are limited to the tested states.

## Boundaries

These checks used synthetic data. Live provider availability, private routes, public DNS, TLS and external proxy configuration were outside this run. Review [security](SECURITY.md) and [provider terms](LICENSES.md) before publishing.
