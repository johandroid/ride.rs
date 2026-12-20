# Data source inventory & verification gate

*Research snapshot: 2026-12-16. Candidate sources are not integrated, quotas/auth/licenses must be rechecked when coding.*

| Source | Intended use | Official reference | Licenses / constraints / TODO |
|---|---|---|---|
| Topcoat | fullstack Rust framework | https://github.com/tokio-rs/topcoat & `llms.txt` | MIT per README; upstream experimental, pin exact revision; v0.12.1 workspace observed |
| AEMET OpenData | forecasts / alerts / stations | https://www.aemet.es/es/datos_abiertos/AEMET_OpenData | free API key, conditions and specific datasets to confirm; municipal forecast granularity may differ |
| Meteocat | Catalonia municipal forecast, stations, radar if permitted | https://apidocs.meteocat.gencat.cat/documentacio/prediccio/ | confirm access, hourly horizon, API limits, radar usage licensing |
| SCT open traffic | dated incidents | https://transit.gencat.cat/ca/el_servei/dades-estadistiques/dades-obertes/ | official open RSS/open dataset; test updated fields, location/direction, status, quota |
| SCT cameras | cameras metadata, photo link | https://analisi.transparenciacatalunya.cat/Transport/C-meres-de-tr-nsit-a-les-carreteres-de-Catalunya/3tzz-6b9y | camera metadata does NOT automatically license every image; verify capture timestamp and image rights |
| OSM | roads and geometry | https://www.openstreetmap.org/copyright | ODbL attribution and compliance; commercial implications review |
| OSM Foundation public tiles | possible development only | https://operations.osmfoundation.org/policies/tiles/ | NOT assume unlimited/commercial/offline permission. Prefer self-hosted area-limited tiles |
| Open-Meteo | optional forecast fallback | https://open-meteo.com/en/pricing | free hosted API non-commercial; no automatic right for commercialization |
| DGT NAP | optional roads coverage | https://nap.dgt.es/en/dataset/incidencias-sct | investigate license/feed availability and duplication with SCT |
| codebase-memory-mcp | development-only MCP | https://github.com/DeusData/codebase-memory-mcp | local indexing, not deployed app component |
| RTK | development CLI output optimizer | https://github.com/rtk-ai/rtk | development-only, not an MCP server; installation/integration must be verified |

**Required provider audit columns before shipping:** tested endpoint, fields, update frequency, authoritative timestamp, auth, request rate/budget, attribution text, cache/storage rights, public display rights, commercial rights, last tested UTC, source revision, error handling.

**No claimed live vehicle traffic flow** unless a specific lawful current speed/ETA source is tested end-to-end. Incident feeds are not live traffic velocities.

## Implementation overlay · 2026-12-16

This table supersedes the initial candidate status. Unknown rights block publication. No commercial clearance granted.

|Service|Scope and access|Cadence and retention|Evidence and gaps|
|---|---|---|---|
|Open-Meteo /v1/forecast|Opt-in personal, no key, public city grid, hourly precipitation totals, gust and 2 m temperature|30–60 min per process plus backoff, single SQLite entry, 75 min display limit|Six rows checked for Terrassa, grid 41.582542 / 1.9974555. Retrieval timestamp only. Hosted noncommercial, CC BY 4.0. Verify limits and retention again before distribution.|
|Photon /api|Private OSM index, first result, operator access controls|Manual query, no persistent results|Mock HTTP only. Apache 2.0 engine, data licensed separately.|
|Valhalla /route|Private OSM graph, OSRM-format GeoJSON, distance and estimated duration|Per submission, no persistent results|Mock HTTP only. MIT engine. Toll effects, routing controls, deduplication and turn accuracy need validation on real graph.|
|MapLibre|Local library, no remote basemap|Static assets|Canvas exercised with synthetic lines. No tile license assumed.|
|AEMET, Meteocat, SCT and DGT|Unavailable in this build|No fetching or retention|Authentication, quotas, field semantics, directional matching, cache and reuse permissions remain unverified. No weather alerts, cameras, radar or traffic claims.|

## Current regional planner

| Source | Refresh and scope | Limits |
| --- | --- | --- |
| [SCT incidents](https://analisi.transparenciacatalunya.cat/d/uyam-bs37) · [GML](https://www.gencat.cat/transit/opendata/incidenciesGML.xml) | Shared request every five minutes. Hide reports older than 15 minutes at render time. | A marker within 200 m may concern another road or direction. |
| [SCT cameras](https://analisi.transparenciacatalunya.cat/d/3tzz-6b9y) · [GML](https://www.gencat.cat/transit/opendata/cameres.xml) | Shared catalog every six hours, hidden after 24 hours. Images open at the provider. | Fetch time describes the catalog. No image freshness or redistribution rights are implied. |
| [Open-Meteo](https://open-meteo.com/en/docs) | Nine days for eight public OSM locations, normally refreshed every 30–60 minutes. Shared SQLite entry expires after three hours. Advice requires data younger than 75 minutes. | Model cells can overlap. Values cover precipitation, probability, gusts, temperature and WMO code. They do not measure road conditions. See [terms](LICENSES.md). |

The SCT feeds were checked without credentials. Refresh times are application settings with backoff on errors. The last normalized SCT response is held in memory with a 2 MB input limit per source. Open pages retain their query time until refreshed.

Direction matching uses C-58 markers 2 and 9 and B-10 markers 1 and 7 with 150 m tolerance. Conflicts remain unconfirmed. Position filters can miss queues that extend beyond the reported point. Weather groups contiguous segments by cause and risk and selects the nearest public reference within 6 km of each segment midpoint.

## Map and graph provenance

[Geofabrik Catalonia](https://download.geofabrik.de/europe/spain/cataluna.html), © OpenStreetMap contributors, ODbL 1.0. The simplified map at `/valles.geojson` uses the 2026-12-15 extract, MD5 `08e302525f62a35f0b8091aaa9d6dfa5`. The graph at `/roads.bin` uses the 2026-12-18T21:21:19Z extract, MD5 `8f5ab4266f5f5b2b41135ee44c379bcc`. It includes 250,935 vertices, 360,594 directed edges and 2,903 simple turn restrictions. Public way references are 27874594 and 41381596. Legal access, complex restrictions and turn-by-turn navigation are outside its scope.

The lunar illustration uses the [January 2000 new moon](https://eclipse.gsfc.nasa.gov/phase/phases1901.html) and [mean synodic month](https://eclipse.gsfc.nasa.gov/phase/phasecat.html). It approximates the phase, not visibility or sky position.
