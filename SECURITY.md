# Security boundary

## Ride.rs on the storm · 2026-12-19

The root planner computes both directions on the server from the bundled OSM graph. Coordinates are passed in Topcoat request bodies, never sent to the weather or traffic providers by this planner. Keep bodies out of access, debugging and error logs, including reverse proxy logging. The weather cache is shared and restricted to public forecast data. The camera link opens the SCT host only on request. The public package omits route files and their mounts. Never enable PRIVATE_INSTANCE or mount LOCAL_TRIP on a shared site.

Only opt in to saved points on a trusted browser profile. Site scripts and anyone using that profile can read local storage. Use the forget action to delete the saved pair, including on an old installation with a different origin. TLS and rate limits on route recalculations are required for an Internet-facing installation. Review the Topcoat script policy below before doing so. No public deployment has been made.

## Advanced panel and shared hardening

Keep this build on localhost. No user login, analytics or app request logs. Topcoat receives submitted text through a shard. Photon gets search text and Valhalla gets coordinates. Operate both privately without access or query logs. Do not put credentials in service URLs. Never publish the internal endpoints. Disable proxy logs, set body and header limits, enforce rate and concurrency limits, and validate allowed hosts and origins at the trusted edge before any public exposure.

The server enforces a 16 KiB extractor limit, 160-byte search bounds, three concurrent routing plans, fixed configured origins, redirect rejection, six-second routing timeouts, capped response sizes, 600 km endpoint separation and 800 km path limits. Invalid inputs return unavailable. The fixed forecast service never receives user searches. The service worker returns a static disconnected page on navigation failure without storing responses.

The page layer sets no-store, nosniff, no-referrer and a self-only default CSP with blob workers, data/blob images and inline styles. Topcoat 0.12.1 failed to compile shard expressions without script-src 'unsafe-eval' in Chromium. This exception weakens XSS defense. Review again before release. Verify header coverage of generated endpoints, shard input size enforcement, rate limiting, malformed upstream data, provider budgets across restarts, and browser dependencies. A green cargo audit does not cover npm assets or container packages. Images are tagged, not digest pinned.
