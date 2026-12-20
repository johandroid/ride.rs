# Ride.rs on the storm · licensing

Copyright © 2026 Ride.rs on the storm contributors.

The original program, scripts, documentation and artwork to the extent owned by the contributors are free software. You may redistribute and modify them under the [GNU General Public License](LICENSE), version 3 or any later version published by the Free Software Foundation, at your option. SPDX identifier `GPL-3.0-or-later`.

The program is distributed without any warranty, including implied warranties of merchantability and fitness for a particular purpose. Keep notices, identify changes and dates, and provide corresponding source when distributing binaries as required by the license. Commercial use of the program is permitted.

## Distribution

The Linux archive includes `source.tar.gz` and `vendor.tar.gz`. Extract both into the same empty directory for the project, build instructions, Cargo sources and dependency notices. The [inventory](docs/dependencies.tsv) lists Cargo packages including target-specific dependencies. Review operating system and toolchain notices separately. When distributing the runtime image, make corresponding source available too. Image notices live under `/usr/share/doc/tiempo`.

Topcoat 0.12.1 uses MIT. MapLibre GL JS and CSS 5.6.1 retain their [original notices](apps/web/src/assets/LICENSE.txt), included as `MapLibre-LICENSE.txt`. [MapLibre source](https://github.com/maplibre/maplibre-gl-js/tree/v5.6.1). Playwright and axe-core are test tools. The banner and four illustrated scenes were generated for this project.

## External data

- [© OpenStreetMap contributors](https://www.openstreetmap.org/copyright). The [simplified map](apps/web/src/assets/valles.json.gz) and [road graph](apps/web/roads.bin) are derived databases under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). Keep attribution visible and review share-alike requirements for modified databases.
- [Open-Meteo](https://open-meteo.com/en/terms). Forecast data are attributed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The app converts timestamps, selects a forecast window, groups areas and classifies risk. The free hosted service has quotas and noncommercial terms. Use a suitable provider or agreement for commercial hosting.
- [Servei Català de Trànsit](https://transit.gencat.cat/), Departament d’Interior i Seguretat Pública, Generalitat de Catalunya. The app displays incident records and links to official camera images. It does not redistribute photographs or grant rights to them. Review provider terms before publication.

See [source details](SOURCE_REGISTER.md) and the [regeneration guide](README.md#change-the-planner). Relative links refer to the extracted project root.
