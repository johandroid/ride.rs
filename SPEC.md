# Ride.rs on the storm — Product & Engineering Specification

**Version 3.** [Current contract](docs/REQUIREMENTS.md) supersedes every conflict below including §13–14. Arbitrary journeys and distinct alternatives are core alongside configured commutes. SQLite is mandatory for shared data only. Ship es/ca/en, adaptive refresh, independent closure priority, bounded regional routing and a PWA where feasible. See PROGRESS.md for implementation evidence.

## Historical baseline

**Version:** 2.0 • **Date:** 2026-12-16 • **Status:** implementation contract / not yet implemented
**Primary language:** Spanish (Spain) • **Timezone:** `Europe/Madrid` • **Units:** SI • **Primary user:** motorcyclist; car mode supported.

> IMPORTANT: This file is a specification, not a deployed system. The `preview/` folder contains a deliberately synthetic UI prototype, NOT live conditions. No guessed traffic times, geographical coordinates, or verified road observations may enter production data.

## 1. Product vision and outcome

Build a visually exceptional, commercial-grade, privacy-conscious, self-hostable road-weather intelligence dashboard for travel between Terrassa and Barcelona. **Decision first, evidence second**: in under five seconds a user must understand **IR / PRECAUCIÓN / TREN / NO RECOMENDABLE** for each direction and time, why, data freshness and confidence, and which of three road corridors fares best. After that, interactive map, schedule comparison, forecast, road cameras, and detailed sample-point data allow drilldown.

The initial version shall be private and non-commercial, with no paid API or external analytics. Architecture must allow future commercialization **only after explicit licensing review** of data, maps, camera images, routing, and branding. Never equate free-to-use personally with free-to-resell commercially.

### Non-goals
- No Telegram/push/email alerts; no user accounts, login wall, invasive telemetry, ad pixels or Google Analytics.
- No storage of personal browsing/request histories, geolocation history, or planned trip history.
- No promise of live traffic speeds, future traffic prediction, or 30 independent measured stations if sources do not support them.
- No artificial claim that the absence of an icon means the road is safe.
- No Google Maps, Google fonts, Google cookies, or compulsory third-party browser requests.

## 2. Technology decisions (binding)

- **Entire application logic, server-rendered UI, forms and state definitions in Rust, using `tokio-rs/topcoat`**. Tokio is the async runtime; Topcoat is the primary full-stack web framework, not Leptos, Dioxus or a custom Axum UI. Topcoat produces SSR HTML; its client signals compile into JavaScript without a WASM bundle. Do not gratuitously add WASM.
- Use **Topcoat `#[page]`, `#[component]`, `#[shard]`, `#[procedure]`, `view!`, signals, `$(...)`** as supported by the version pinned in `Cargo.lock`. Use its asset pipeline, templates, CSS/Tailwind option, reusable/vendored Topcoat UI components. Read **`llms.txt` in the upstream repository and docs/examples BEFORE coding**. Do not assume APIs from other Rust frontend frameworks.
- Map rendering uses a small, isolated, auditable **MapLibre GL JS** adapter, because browser-side map rendering cannot be implemented entirely in Rust with Topcoat's HTML primitives today. Treat this as a tightly scoped exception for rendering only; app/logic/state/domain remain Rust. If a credible Rust-rendered map alternative is validated, compare complexity, bundle, licensing and accessibility; do not use a WebGL rewrite. Keep adapter in one module, consuming server-defined GeoJSON and emitting selection events. MapLibre must be served from our own static assets.
- A single application service/container for v1, multi-stage image; Docker Compose, port 8080 locally. No mandatory Redis/PostgreSQL. Memory cache plus optional lightweight on-disk bounded snapshot cache (SQLite or equivalent) for graceful restart and provider throttling, **never** user request history. Cache is shared across visitors and keyed by provider/location/time windows, not user/device identity.
- Avoid microservices or overengineered CQRS. Use explicit ports/adapters and strongly typed domain structs, not abstract factories for every function.
- Support local fixture mode requiring no API key or Internet, for deterministic UI/demo/tests. Production mode must visibly indicate unavailable sources.

**Topcoat maturity:** upstream README says *early-stage and experimental; expect breaking changes*. Pin an exact verified Git commit or published release and verify toolchain (upstream workspace documented `0.12.1`, Rust >=1.99 at research date; check again at implementation). Keep topcoat-specific code isolated in `apps/web` from providers/domain. Zero silent framework substitutions.

## 3. Navigation and information hierarchy

### Primary desktop layout
- Slim top bar: wordmark TIEMPO; data freshness with last successful UTC timestamp translated to local; health/source count; refresh control with cooldown; theme; small info affordance.
- Large left-hand **executive overview** (around 38% width): title `¿Cómo está la ruta?`, compact `AHORA / PREVISIÓN` segmented picker, direction `Terrassa ↔ Barcelona`, transport `Moto / Coche`, date and hour picker in forecast mode, route comparators C-58+B-10 / A-2 / C-16.
- Each corridor card: **single unmistakable verdict** plus sentence of primary concern (e.g. `Lluvia localizada en Ripollet`, if actually supported); next most relevant hazard; evidence quality; time specificity; toll flag; estimate badge if time is available from a genuinely licensed feed.
- Large right-hand map (about 62%): dark editorial neutral basemap, route geometry in distinct subdued hues; **only consequential hazard glyphs** pinned to the correct affected road segments; optional translucent segment overlays for severity, incidents and forecast coverage; selected route is visually dominant. No 30 permanent dots. No fake live speeds.
- Below fold: **Best departure times** 6–12 suggested slots scored over the full journey; visually prominent recommended row with green wash + left accent + explanatory text, accessible label, not color-only; **Five-day outlook** mini-strip of daily route verdicts; **Incident/camera section** collapsible; **30-point detail** collapsible virtualized/filterable table. Relevant unavailable data visible explicitly.

### Mobile layout
- Top verdict first, instantly scannable; sticky date/vehicle selectors; route cards; wide map at ~300–400px height; bottom summary and accordion sections. Single scroll column; no horizontal page scroll; touch 44px targets; map expand full-screen optionally.

### Detail accordions (closed by default)
1. `Puntos del recorrido (30+)`: location reference, source granularity, observation vs forecast, mm/h, probability %, gust km/h, wind sustained km/h, relative crosswind, temp C, humidity %, confidence, data time, missing tags.
2. `Horarios recomendados`: ordered candidate departures with full-route profile and reason for ranking, highlight best *supported* option (if insufficient coverage, say no recommendation).
3. `Incidencias y cámaras`: official SCT incidents with source time, camera photos with timestamp, link and attributions. Camera media should be on-demand, lazy loaded via backend proxy only if legal and permitted. No automatic endless scraping.
4. `Fuentes y calidad`: provider status / observed vs predicted / last fresh, uncertainty, license and unavailable feeds.

### Visual principles / product quality
- A premium data-product aesthetic, not a crowded admin template: ink/slate backgrounds, ivory text, mint/seafoam positive, amber caution, coral dangerous, cyan for weather, slender borders and careful spacing; optional light theme equally refined.
- Distinct typographic roles: strong display numbers/verdicts, restrained utility labels; locally bundled permitted fonts. Consistent 8px spacing scale, refined icon strokes, high contrast WCAG AA minimum.
- Use sparklines/rain bars/risk intervals and compact tables instead of dozens of badges. Severity always has text+shape+color; never rely solely on green/red. Show sources in tooltip/inspector; explain derived risk and uncertainty.
- Empty map = no confirmed relevant adverse phenomena **within checked coverage** only. Explicit coverage/freshness ribbon remains even if there are no icons.
- Skeletons should resemble layout and prevent jumps; stale card marked stale; partial provider failure never renders a healthy-looking blank response.

## 4. Route model and geographic truth

There are three alternatives, each in both directions. Each shall contain at least **30 regularly distributed, topology-aware evaluation positions per direction** once authentic geometries have been acquired. **Sampling points are analytical positions, not sensors**, and may reuse municipal/gridded forecasts or the same station; independently measured count must be shown separately. No fake geocoordinates, road lengths, segment shapes, kilometre marks or travel times.

### Route A: C-58 + B-10
Reference travel order outbound: Avinguda del Vallès, Terrassa → C-58 Terrassa km 17.73 → Sant Quirze/Sabadell km 15.24 → Barberà km 7.08 → Ripollet km 6.15 → Montcada km 1.82 → Nus de la Trinitat km 0.50 → B-10/Ronda Litoral link at Besòs → Sant Adrià / coastal Poblenou → exit 23 Poblenou/Bac de Roda → 5 local streets to Barcelona office. Reverse for return. **The final five streets and exact endpoint are unresolved**; do not fabricate them. Use a user-editable endpoint location locally in route configuration; if absent stop route at exit 23 and mark unresolved.

### Route B: A-2
Alternative corridor via A-2 must be resolved from actual OSM road graph and confirmed start/end, not a straight connection or inferred through-city roads. Explicitly document where it joins/leaves A-2, junctions and direction-specific constraints. If the route cannot be verified, show `RUTA PENDIENTE DE VALIDACIÓN` instead of plotting a fabricated line.

### Route C: C-16 / Túnels de Vallvidrera
Same constraints. Segment tunnel interiors, portals, ramps, exposed viaducts, toll plaza; distinguish weather exposure outdoors vs inside; add explicit **toll cost unknown** unless a dated official tariff was verified. Road closures/restrictions are route directional.

### Geometry pipeline
- Extract OSM road graph in a controlled, documented offline preparation process using .pbf regional extract or a policy-compliant routing engine. Prefer preprocessing and shipping route geometries as versioned GeoJSON, not online routing per page view. Road network license attribution and share-alike considerations documented.
- Obtain explicit route verification evidence: road ways, direction, exits, traces, endpoints, chosen turn restrictions. Allow revalidation and geometry version/hash; no phantom points. Generate sample positions as distance-along-polyline, distribute adaptively near exits, bridges, exposed segments and known hazard changes. 30 min each route/direction, no claim of 180 distinct geographic positions.
- Schema includes `route_id`, `direction`, `geometry_version`, `sample_id`, distance-along-route, lat/lon sourced from validated geometry, road reference, cover classification (`open`, `tunnel`, `portal`, `unknown`), heading from polyline tangent, road elevation only if sourced. Avoid inventing elevation for icing risk.
- Route comparison must not assert faster travel absent licensed live speed/ETA. Public incidents alone are insufficient to derive reliable network speed. Offer `Traffic: incident reported / no verified traffic flow available`.

## 5. Hazard overlay logic

Map must show **icons only when actionable**, never all 30 points. Backend aggregates adjacent affected sample points into contiguous road segments, with a single semantic hazard per segment/category and optional cluster on zoom-out. Overlapping categories combine with `+n` indicator, accessible details on click/tap. Never conflate municipal forecasts with pixel-local sensors. Confidence shading optional.

| Hazard | Glyph | Trigger (initial policy; configurable, not official safe thresholds) | Source requirement |
|---|---|---|---|
| Rain | cloud/rain | intensity > 0 or meaningful calibrated probability at trip time | forecast with timestamp + lead time |
| Gusts | wind | motorcycle crosswind/gust threshold, see policy | gust & direction (or warn direction unknown) |
| Ice / frost | snowflake | actual ice bulletin OR compound cold+wet risk; *risk*, not asserted ice | authoritative evidence or explicitly labelled model inference |
| Snow | snowflake/cloud | actual bulletin or forecast precipitation type | data type/time |
| Humidity/visibility | fog | humidity alone must NOT trigger `fog`; require visibility/fog report; elevated humidity is a secondary detail only | observation or trusted forecast |
| Flooded road | waves | official road incident/alert | SCT event with location/date |
| Accident/closure/works | alert / cone / x | official active incident and direction | SCT, source age checked |
| Severe missing data | hollow question mark on card, not false hazard marker | stale/unavailable coverage | coverage metadata |

**Overlay controls:** Relevant hazards / Rain layer / Wind layer / Incidents / Cameras / Source coverage. Default only actionable icons, route lines, selected route. Camera glyph is a small neutral camera only when feed is valid, and optionally hidden until camera overlay selected.

## 6. Weather and traffic domain

Each value includes `{value?, unit, source_id, observed_at?, issued_at?, valid_from, valid_until, fetched_at, location_geometry_or_area, granularity, type: observation|forecast|derived, quality, expiry}`. Missing = null, **not zero**. `0 mm/h` requires an actual zero from provider valid for exact window. Forecast probability and rate are different quantities, never substitute. Use data-version schemas and provider converters.

Rain: mm/h + %, wind: mean + gust km/h and meteorological direction, temp C, RH %, visibility when available, snow/ice official flags, radar nowcast frame age. Crosswind: heading and wind *from* direction (normalize met convention), calculation tested across angular wrap. Never claim crosswind with missing direction. Weather along route: interpolate from trustworthy gridded fields if permitted; station proximity not equal coverage; maintain spatial provenance.

**Time logic:** now=latest observation plus near-term forecast; selected day/hour: hourly forecast if available; support next 5 days only to common reliable provider horizon; if hourly unavailable show daily and do not invent hour-specific values. Directional departure-time logic uses travel ETA ONLY when sourced; if no valid ETA, compare simultaneous weather windows and clearly label as approximation, or no precise optimal hour. Store TZ-aware timestamps in UTC internally, display Europe/Madrid DST-safe, filter historic dates.

**Risk outputs:** `IR`, `PRECAUCIÓN`, `TREN` (motorcycle mode), `NO RECOMENDABLE`, and `SIN DATOS SUFICIENTES` as a separate epistemic state. In car mode use `ALTERNATIVA RECOMENDADA` or `PRECAUCIÓN` when appropriate, not `TREN` as universal verdict. Distinguish _can travel_ vs _data confidence_. Priority: verified rain anywhere along intended window; then severe gust / crosswind; ice/snow/closures; finally comfort. Specific thresholds are adjustable and must be user-testable, with caution against treating them as safety guarantees. Derive a deterministic `Reason[]` with segments, time, evidence, uncertainty. No blending numeric weather/traffic risk into a misleading opaque score without explainability.

## 7. Data source strategy, licensing and provenance

Candidate **official** sources to research/implement as adapters:
- AEMET OpenData (free registered API key): hourly municipality, alerts/observations where available; source limits/licensing checked.
- Meteocat API/available open data: municipal forecasts and XEMA stations; verify API authentication, scope, quota, attribution and radar reuse before implementing. Municipal dataset horizon is NOT necessarily five days hourly.
- SCT/Gencat: official open incidents feed and cameras dataset; verify incident status/geometry/direction, image retrieval URLs, licensing, timestamp, camera availability.
- DGT/NAP as optional coverage for national roads if genuine accessible current feed exists; do not pretend.
- Open-Meteo: optional non-commercial augmentation **not acceptable as a default dependency for a commercial paid release**; document restrictions and self-hosting/enterprise alternatives. Never claim free API allows unlimited commercial use.
- Map OSM road geometries with license/attribution. Basemap: self-host area-limited tile pack, source and style via permitted licensing; **do not use OSM public tile server as production unlimited backend**.
- Actual live traffic flow/ETA: declare `not available` until verifiable no-cost licensed provider found. Cameras show condition visually, not automated speed or weather certainty.

Every provider adapter must have explicit fetch intervals, request quotas, circuit breaker, timeout, cancellation, conditional GET where supported, key scope, attribution, unit normalization, schema validation and provider status. Never scrape unauthorised websites as fallback. Maintain an auditable `SOURCE_REGISTER.md` with verified endpoint/URL/auth/limits/legal suitability, checked timestamp, and product-usage eligibility.

## 8. Refresh and caching

Server aggregator runs **independently of page loads**. On process start serve cached snapshot immediately if within stale allowance, then refresh in background. Typical *starting suggestions only*: current weather every 10–15m, incident data every 2–5m, forecast hourly every 30–60m, cameras only on expansion/up to 1–5m as provider permits; adjust to published quotas and source publication frequency. Add ± jitter, exponential backoff on 429/5xx, concurrency limits, error budgets, request coalescing, TTL + stale-while-revalidate, ETag/Last-Modified if supported. Client reconnect refresh via SSE, or Topcoat live/shards if verified; client polling fallback at 30–60s only to our backend cached endpoints; web page never calls official providers directly.

On-demand manual `Actualizar` is rate-limited and requests a snapshot recomputation, **not** unrestricted upstream API refetch. Show `Actualizado HH:mm`, individual provider ages and stale banner. Cached provider data may be retained temporarily on disk with bounded TTL; no personal history. Restart recovers safe snapshot but marks stale when too old. Avoid scheduled per-user notifications.

## 9. Dashboard interactions / UX acceptance

1. Landing `/`: show route cards and verdict without navigation; content skeleton resolves, status and freshness visible, no evidence fabricated.
2. Switch mode, date/hour, direction or vehicle: route cards, map overlays, details, recommended rows all update coherently and atomically; display `pronóstico emitido` vs `observado`.
3. Selecting C-58/A-2/C-16 highlights route on map, changes expanded data and relevant alerts.
4. Map zoom clusters nearby hazard icons, tapping affected segment opens rich popover with type, measured/predicted, time, magnitude, source, limitations.
5. No alerts -> calm map; explicit `No hay alertas verificadas en la cobertura consultada` + coverage and last update.
6. Future selection outside provider horizon -> `Sin previsión horaria disponible`, not interpolate invented time.
7. Departure table supports sorting by worst rain/gust, safe selected row, and unavailable if no evidence. Recommended row green tint and text `Hora sugerida` for accessibility.
8. Five-day strip displays each day with weather icon/label, route severity, and uncertainty. On click selects date; hourly if available.
9. Incidents and cameras collapsed by default; clicking fetches bounded camera image, preserves attribution and timestamp. Malformed camera feed -> graceful fallback.
10. Mobile: no map markers obscure route; all controls accessible with keyboard and touch.

### Example of precise visual labels
- `PRECAUCIÓN · Rachas previstas de 41 km/h en el Besòs · 17:00–18:00 · AEMET forecast, issued ...` only if all fields sourced.
- `IR · Sin precipitaciones indicadas en 26/30 puntos de análisis · 4 puntos sin cobertura` (not “ruta garantizada seca”).
- `SIN DATOS SUFICIENTES · Tráfico fluido no verificable` when traffic speeds absent.

## 10. Repository architecture & contracts

```
tiempo/
  Cargo.toml                # workspace, pinned deps, lint settings
  Cargo.lock
  apps/web/                 # Topcoat app, SSR routes, components, live updates
  crates/domain/            # routes, weather, event, risk types, deterministic rules
  crates/application/       # use cases, snapshot service, orchestrator
  crates/adapters/          # AEMET, Meteocat, SCT, DGT, map geometry and clocks
  crates/storage/           # cache in-memory; optional snapshots SQLite
  crates/geo/               # geometry validation, sampling, heading, intersection
  assets/                   # bundled JS map renderer, CSS, icons, fonts, map tiles
  config/routes/            # validated GeoJSON + metadata, source evidence
  config/policy.toml        # configurable risk & freshness parameters
  fixtures/                 # deterministic synthetic provider responses
  tests/                    # contract, integration, E2E and golden cases
  docs/                     # ADRs and visual QA, attribution and source register
  compose.yaml Dockerfile .env.example
  SPEC.md AGENTS.md
```

All Rust code in domain/application independent of Topcoat; trait-based ports for sources, clock, snapshots and geometry store, mockable with offline fixtures. `Arc` shared service context; avoid ambient globals. Web endpoints (examples, refine to Topcoat supported handler syntax): `GET /`, `GET /health/live`, `GET /health/ready`, `GET /api/v1/snapshot?direction=...&vehicle=...&at=ISO8601`, `GET /api/v1/routes`, `GET /api/v1/sources`, `GET /api/v1/incidents`, `GET /api/v1/cameras/{id}`, `GET /events` if SSE validated; optionally `GET /api/v1/openapi.json`. Validate bounded ISO times, route ids, source response sizes, camera ids, and server-side fetch URLs (SSRF). Prevent uncontrolled user-provided upstream URLs.

Use a versioned `Snapshot` domain schema: `generated_at`, `data_as_of`, `time_mode`, `target_time`, `routes[] {id,direction,status,confidence,coverage,reason[],segments[],sampling_points[],travel_time?}`, `provider_health[]`, `incident[]`, `camera[]`, `disclaimers[]`. Version and test JSON serialization, include raw-source provenance as IDs not secrets.

## 11. Security/privacy/operations

No authentication at owner's request, but **DNS obscurity does not provide authentication**. The public domain may be discovered. Since the service is read-only, reduce exposure: only GET/HEAD public routes; rate limit, strict CSP allowing own assets only, no unsafe inline script or remote trackers, URL query limits, max response sizes, sane CORS, security headers, dependency audits, no user IP tracking logs by default. Local reverse proxy controls HTTPS, X-Forwarded-* only from trusted proxy, no trust in arbitrary client headers. Developer endpoints disabled in production. Provider keys only from runtime env/secrets, never included in HTML or logs. Camera proxy domain allowlist, short TTL and image MIME/size limits. Pin base image by digest once verified, nonroot runtime, read-only FS where practical, healthcheck, graceful shutdown, resource limits.

Compose must boot fixture mode with `docker compose up --build` and no credentials. Production mode accepts official API key(s) via env, and `.env.example` contains placeholders. Document deployment behind owner-managed reverse proxy on `ride.example.org`. No external JS/CDN request, except only source-authorised remote map tiles if explicitly configured and disclosed. Build may download crates, but deployed browser must be self-contained.

For potential commercialization: audit OSM/ODbL attribution, map tiles, weather-data redistribution, camera photo rights, Open-Meteo free API restriction, original imagery/icons/fonts, trademark/domain. Keep license metadata for every external dataset. Product's source license is owner decision, not inferred from deps.

## 12. Performance and quality gates

- Local-first TDD: unit tests for crosswind math, timezones/DST, threshold policies, coverage detection, no-data paths, aggregation/segmentation, provider parsing/normalization, caching backoff, dedup and route direction.
- Property tests for geometry linear referencing, invalid coordinates, heading wrap and probability boundaries; contract tests with provider fixtures checked against official schemas; HTTP tests for SSR/JSON, bad input, 429, partial outages; integration tests with mock HTTP server; browser E2E keyboard/mobile/desktop in headless browser.
- Strict Rust `clippy`, `rustfmt`, `topcoat fmt --check`, deny unsafe in application; no `unwrap` in provider/runtime paths except well-justified invariants. `cargo test --workspace`, supply chain scanning optional; tests on every PR.
- Performance target (not promise): first meaningful cached HTML <1.5s on modest server, map interactions smooth at 30+ segments, static assets efficient, low memory; measure and report, do not claim passed without testing. Screen widths 360, 390, 768, 1280, 1440, 1920; dark/light contrast and reduced motion.
- Snapshot responses reproducible given fixture+clock; provider errors must never become zero rainfall or clear road indicators.

## 13. Plan of implementation, mandatory gates

**Phase 0 — Research and route truth**: read Topcoat `llms.txt` + examples, pin version, verify provider URLs/terms, verify route road geometry, build source register. Set up Codebase Memory MCP and RTK if available and vetted. End gate: ADRs + testable skeleton + known unknowns.

**Phase 1 — Premium UI in fixture mode**: implement the exact look in `preview/` as real Topcoat components; static bounded map tile solution or vector geometry demo; cards, controls, hazard overlays, accordion, 5-day, recommended departure row, responsive, accessible, screenshot comparison. End gate: polished UI review, no fake live labels.

**Phase 2 — Accurate domain engine**: weather/risk models, crosswind, topological route sampling, point aggregation; TDD; mock adapters. End gate: deterministic risk report and provenance.

**Phase 3 — Real data**: SCT first, then AEMET/Meteocat, cameras if permitted. Provider throttling/cache/health, on-demand refresh; test partial failures. No upstream images if license disallows.

**Phase 4 — Production readiness**: multi-stage Dockerfile + compose, security, local 8080, tests, performance, docs/licensing audit and deployment guide. Independent service proxy/DNS handled by owner.

Never skip UI quality gates or silently invent missing source capabilities. Provide runnable increments and CHANGELOG of actual verifications performed; keep unimplemented checklist honest.

## 14. Definition of done

- `docker compose up --build -d` works locally at `http://localhost:8080` in fixture mode and live mode with valid credentials, with documented limitations.
- A genuinely Topcoat-based SSR app, no Leptos fallback, Rust-based domain/UX controls, only audited minimal map-JS bridge.
- 3 route options, both directions, 30+ validated sample positions/direction for each **when geometry verified**; otherwise route explicitly marked unavailable, never faked.
- Clear verdict+reason+confidence at first paint; relevant map icons only; full details collapsed, camera view on request, five-day forecast with explicit horizon.
- Time picker `now` or future, strong date/time semantics; no automatic API storm, clear stale data policy; transparent observed vs forecast.
- No user query logging, Google scripts, alerts, paid APIs, unverified traffic ETA, or unlicensed map tile use.
- Repeatable unit/integration/E2E checks, accessible on mobile, realistic visual QA, source register, Docker operation guide and clean docs.

## 15. Reference documents in this bundle

`ARCHITECTURE.md` describes flows/contracts, `DESIGN_SYSTEM.md` visual conventions, `UX_ACCEPTANCE.md` interaction tests, `SOURCE_REGISTER.md` source/license gate, `AGENTS.md` coding agent guidance, `MCP_RTK.md` setup, `docs/architecture.svg` diagram, `docs/dashboard-mock.svg` visual wireframe, `preview/index.html` a synthetic static visual example, `config/policy.example.toml` starting heuristic parameters. All are subordinate to verified provider semantics and the source of truth in this SPEC.
