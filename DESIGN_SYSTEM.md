# Design language — TIEMPO / Road Weather Intelligence

**North star:** a high-end intelligent mobility console, combining understated cartographic precision with spacious editorial product design. Not a generic admin panel. Visually comparable in craft to polished transport/navigation apps without copying their proprietary visual identities.

## Design tokens

- Background: `#090F16` (night ink); elevated: `#111B25`; card: `#15212B`; hairline `#263440`.
- Text: `#EEF4F3` primary, `#A3B4BB` secondary, `#788C94` tertiary.
- Positive: `#82E0B8` (use when verified), caution `#F8C375`, dangerous `#FC8D80`, evidence unavailable `#9EAAB5`, precipitation `#79BDEA`, map route A `#95E4CA`, B `#9ABDF7`, C `#E3B5E5`.
- Backgrounds for verdicts are **subtle tints**, never large saturated status blocks; status expressed via icon, headline and explanatory copy, not color alone.
- Fonts: high-quality locally served open-licensed sans-serif if legally bundled during implementation; no font binaries in spec bundle. Fallback: system-ui. Monospaced/tabular numbers for metrics.
- Border-radius: 12 controls, 18 cards, 24 hero panels. Spacing base 4, cadence 8/12/16/24/32/48. Clear alignment and optical hierarchy.

## Layout

Desktop dashboard max-width 1600px. Header 70px; hero section two columns ~37/63 with 24px gutter, map min-height 540px; bottom content with compact forecast + recommended departures. Side panel route cards balanced with headline verdict and clear not-cramped metrics. Mobile stack forecast/decision before map, accordions after.

## Icons / weather semantics

Provide stroke icons, not emoji; local vector assets. 16–20px on badges, 22–26px on hazard pins. Never put condition markers when the feed is missing or normal. Icon halo and soft shadow for map legibility; zoom-level clustering; region/segment width corresponds to active issue confidence; source-specific provenance accessible on click. Prefer map pins showing rain/wind/ice/closure; temperature/humidity in secondary panel unless high humidity also has confirmed reduced visibility.

## Motion

200ms easing for panel transitions; tiny marker appear/disappear (not flashing), respect `prefers-reduced-motion`. Refresh indicator subtle. Avoid UI jumps and map overlays obscuring roads.

## Tables

Dense but readable: compact summary rows, visible units and timestamps, top candidate with pale mint background, side bar, bold `Hora recomendada`, explicit ranking method and error state; no fabricated `faster` without licensed traffic flow data.

## Core screens to implement

1. **Live overview:** now mode, route decisions + large map with sparse alerts.
2. **Forecast explorer:** date/hour + five-day outlook; future hazards on map and time slider.
3. **Details:** accordion sample points + provider provenance, incident/camera gallery.
4. **Phone:** verdict screen with sticky controls, comparative routes and map.
5. **Unavailable:** source outage with stale/partial notification, no falsely reassuring green verdict.

Reference: `docs/dashboard-mock.svg` and `preview/index.html`. UI images and values are intentionally illustrative; replace with fixture-backed or sourced values before labeling live.
