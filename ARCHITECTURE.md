# Architecture — Rust / Topcoat / modular monolith

## Component graph

```mermaid
flowchart TD
  B[Browser: SSR HTML, Topcoat reactivity, local MapLibre renderer] <-->|HTML + JSON + SSE/WebSocket as validated| W[Topcoat web server]
  W --> A[Application service + snapshot manager]
  A --> R[Pure Rust route risk evaluation]
  A --> C[In-process cache + bounded SQLite snapshots]
  A --> G[Verified route GeoJSON + 30+ samples/direction]
  A --> P[Provider scheduler with quotas + backoff]
  P --> M[AEMET / Meteocat]
  P --> T[SCT incidents + permissible cameras]
  P --> X[Additional vetted sources]
```

One Docker Compose application service; tiles/assets packaged locally or a distinct **optional** local tile container. No browser calls to government APIs. SSR first and minimal interactivity only. Topcoat sources reside in `apps/web`, independent Rust crates in `crates`.

## Caching semantics

`ProviderFetched` is a validated observation/forecast product with TTL + as-of; `Snapshot` is generated from provider caches and route data, not a per-user stored trip. On visitor request serve existing snapshot, recompute at most in-memory as needed; refresh scheduler runs independently. Respond stale+age rather than failing closed for transient provider outages; never present stale as live. Exponential backoff and quota budget shared across all requests. Camera images separately gated and short-lived.

## Map geometry pipeline

Offline build from OSM extracts -> manually verified route graph + direction constraints -> actual route polyline and SHA/hash -> adaptive 30+ samples per route/direction -> associate gridded or municipal forecast spatial provenance -> cluster contiguous active hazards -> map geometry with semantically styled overlays. Every datapoint has source scope & reliability. Protect against wrong map matching on parallel carriageways.

## Tunneling / direction / wind

Tunnel interiors may be visually marked as covered, but adverse wet/ice at entrances remains an independent hazard. Wind source direction measured in met conventions, road tangents from verified directional geometry. Crosswind relative to heading is an estimate, and both direction/gust required. Open road sections and exposed links prioritized. C-16 toll flagged but no fabricated amounts.

## Data availability state machine

- `fresh`: fetched within source validity, forecast issued and target relevant
- `stale`: last valid snapshot but source update expired
- `partial`: source missing for some sections/variables
- `unavailable`: no trustworthy source; no positive safety inference
- `invalid`: rejected response/schema/coordinates, not used

Status and confidence are **independent**: `IR` with low coverage can be misleading; instead return `SIN DATOS SUFICIENTES` if coverage below documented threshold.

## External surface

Read-only endpoints for snapshot / route geometry / source status / incident & camera metadata / health; optional streaming service updates. Validate dates and endpoints, no user GPS tracking or personalized accounts. No public remote URL fetch arguments. No upstream provider keys sent to browser.
Regional geocoder and router may run separately on private networks. Arbitrary POST inputs are ephemeral. Configured corridors require separate verification. See docs/ADR.md.
