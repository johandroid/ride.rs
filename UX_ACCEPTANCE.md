# User journeys and acceptance scenarios (Gherkin-style)

## Landing, instant clarity
Given a cached valid snapshot, When / opens, Then a verdict, source age, confidence and one-sentence main issue are visible without expanding details. And no more than active actionable hazards occupy the map; still list coverage.

## Selection consistency
Given a selected vehicle and direction, When time changes to a future hour, Then map, route verdicts, recommended departures and sampled table all refer to the **same chosen instant/window**, with forecast label and provider issued time.

## Distinct safety states
Given 20 of 30 samples lack current coverage, When the risk engine runs, Then it shows incomplete coverage/no sufficient data and not green `IR` solely because rain has not been reported.

## No false icing or fog
Given humidity 98% and temperature 3C but no observed fog/visibility and no ice bulletin, Then no `confirmed fog` or `ice` map pin is shown; display an informative secondary concern only if rules warrant and label inference.

## Recommended hour
Given coherent comparable forecast windows, When the departure table loads, Then the highest-ranking candidate is highlighted in pale green and tagged `Hora sugerida`, and the scoring factors and uncertainty can be expanded. Given insufficient ETA/spatial data, Then the app explicitly labels time recommendation approximate or unavailable.

## Data freshness
Given SCT returns 429 or times out, When dashboard refreshes, Then provider records failure and exponential cooldown, last valid data may display with stale warning, and no repeated fetch storm occurs on browser reloads.

## Interactive camera gallery
Given a legally usable active SCT camera, When section expands and camera opened, Then image fetched once through approved origin/short cache, with source and capture/retrieval timestamps distinguished. Given camera unavailable, display placeholder rather than blank broken image.

## Map
Given a route incident and rain at three adjacent points, When zoom is low, Then adjacent rainfall points collapse to one affected corridor overlay icon, click opens affected extent and evidence; zoom high expands without obscuring route. No issue and complete coverage -> no hazard pins; partial coverage -> missing-data notice.

## Commercial readiness
Given future public/paid deployment, Then each dataset and tile usage must pass documented commercial license check. Free personal API key does not count as commercial permission.

## Accessibility
Given keyboard-only navigation, Then full route/filter/date interaction works; cards/table have focus order and aria labels, data provenance not tooltip-only, semantic status text remains available without color.
