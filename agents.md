# Ride.rs on the storm · contributor guide

Edit **agents.md**. Keep `AGENTS.md`, `CLAUDE.md` and `cloud.md` as relative symlinks to it. Use a case-sensitive filesystem.

## Start here

Check Git status when working in a checkout. Preserve other contributors’ changes. Read [the README](README.md) for the current behavior, [verification notes](PROGRESS.md) for known limits and [decisions](docs/ADR.md) for trade-offs. Older specifications call the project Tiempo. That is still the service and executable name.

Before building, read [SPEC.md](SPEC.md), [ARCHITECTURE.md](ARCHITECTURE.md), [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md), [UX_ACCEPTANCE.md](UX_ACCEPTANCE.md), [SOURCE_REGISTER.md](SOURCE_REGISTER.md) and [MCP_RTK.md](MCP_RTK.md) in that order. Use [the requirements](docs/REQUIREMENTS.md) and SPEC section 14 for scope and quality gates. Treat `preview/` as design history.

Use the code graph for discovery when available. Start with verified facts and open questions. Check the [pinned Topcoat revision](docs/TOPCOAT_REVISION.md) and its upstream `llms.txt` before changing framework code. Keep the full-stack UI on Rust and Topcoat. Prototype the fixture first, add failing tests for new behavior, implement domain logic, then connect providers. Keep changes small and record architectural decisions.

## Code map

- `crates/domain` owns the risk rules. Keep it independent of the web framework. `apps/web/src/main.rs` configures Topcoat, HTTP limits and shared services. `_home.rs` selects the dashboard or classic view.
- `ride.rs` presents the trip. `schedule.rs` compares departures. `roads.rs` computes independent directions. `nature.rs` draws the weather scene. `weather.rs`, `traffic.rs` and `overlay.rs` handle provider data and map placement.
- Keep application state in Rust. Browser code is limited to generated Topcoat code, MapLibre and small adapters for browser features such as dialogs, saved preferences, scrolling and offline behavior.
- Keep all six Fluent catalogs in sync. Preserve original traffic notices. Check keyboard navigation, long translations, both themes, reduced motion and phone widths.

## Privacy and deployment

Run `docker compose up --build -d` for a single synthetic fixture at http://127.0.0.1:8080. Never mix `compose.local.yaml` with `compose.proxy.yaml`. Do not deploy, publish, change shared infrastructure, add paid services or introduce tracking without permission.

No accounts, Google services, mandatory cloud dependencies or user history. Process trip points transiently by POST. Saving the latest pair in the browser is opt-in. SQLite stores only shared provider data. Share refresh quotas across visitors. Never commit addresses, private routes, databases, credentials or screenshots of personal trips.

Label synthetic data. Missing forecasts and missing geometry must remain visible as gaps. Distinguish current incidents from predictions. Never promise a safe journey or claim unverified traffic speeds.

## Before handoff

Follow [Tests](README.md#tests). Rebuild assets with `topcoat asset bundle --bin tiempo`. For UI changes run `sh tests/ride.sh` and `sh tests/browser.sh` and inspect screenshots. Validate Compose and health endpoints for deployment changes. Keep real providers out of deterministic tests.

Check the public file list and checksums from `tools/package.sh`. Preserve GPL-3.0-or-later and third-party notices. Update [licenses](LICENSES.md) and [sources](SOURCE_REGISTER.md) when providers change. Record what you actually ran, failures, remaining risks and next steps. Use focused commits when working in Git.
