use crate::t;
use crate::{
    corridor::commute,
    planner::planner,
    presentation::{language, madrid},
    simulation::dashboard,
    traffic, weather,
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use topcoat::{
    asset::asset,
    context::context,
    router::{page, query_params},
};
#[query_params(error = bad_request)]
struct Query {
    lang: Option<String>,
    view: Option<String>,
}
#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let (code, loc) = language(query_params::<Query>(cx)?.lang.as_deref().unwrap_or("es"));
    let classic = query_params::<Query>(cx)?.view.as_deref() == Some("classic");
    let cx = cx.with(loc);
    Ok(view! {
        <!DOCTYPE html>
        <html lang=(code)>
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <link rel="manifest" href="/app.webmanifest">
                <script defer=(true) src=(asset!("./assets/install.js"))></script>
                <link rel="icon" href=(asset!("./assets/icon.svg"))>
                <title>"Ride.rs on the storm · Terrassa / Barcelona"</title>
                <link rel="stylesheet" href=(asset!("./assets/maplibre-gl.css"))>
                <link rel="stylesheet" href=(asset!("./assets/site.css"))>
                <script defer=(true) src=(asset!("./assets/maplibre-gl.js"))></script>
                <script defer=(true) src=(asset!("./assets/map.js"))></script>
                if !classic {
                    <link rel="stylesheet" href=(asset!("./assets/ride.css"))>
                    <script defer=(true) src=(asset!("./assets/browser.js"))></script>
                }
                topcoat::runtime::script()
            </head>
            <body
                data-zoom-in=(t!(zoom_in))
                data-zoom-out=(t!(zoom_out))
                data-close=(t!(close_dialog))
                data-map=(t!(traffic_map))
            >
                if !classic {
                    crate::ride::home_screen(code: code)
                } else {
                    <header>
                        <a class="brand" href=(format!("?lang={code}"))>
                            <i></i>
                            "Ride.rs on the storm"
                        </a>
                        if *context::<bool>(cx) {
                            <strong>(t!(demo))</strong>
                        }
                        <nav aria-label=(t!(lang))>
                            for l in ["es", "ca", "en", "da", "pt", "fi"] {
                                <a
                                    href=(format!("?view=classic&lang={l}"))
                                    class=(if code == l { "active" } else { "" })
                                >
                                    (l)
                                </a>
                            }
                        </nav>
                        <label class="theme">
                            <input type="checkbox" aria-label=(t!(theme))>
                            "◐"
                        </label>
                    </header>
                    <main>
                        if *context::<bool>(cx) {
                            dashboard(lang: code.to_owned())
                        } else {
                            if context::<traffic::Corridor>(cx).trip.is_some() {
                                commute(code: code)
                            } else {
                                regional()
                            }
                        }
                        planner(lang: code.to_owned())
                    </main>
                }
            </body>
        </html>
    })
}
#[component]
async fn regional(cx: &Cx) -> Result<impl View> {
    let now = jiff::Timestamp::now().as_second();
    let snapshot = context::<weather::Shared>(cx).read().await.clone();
    Ok(view! {
        <section>
            <h2>(t!(region))</h2>
            if let Some(s) = snapshot.filter(
                |s| now - s.fetched < 4500 && now >= s.fetched,
            ) {
                <p>
                    "Open-Meteo · "
                    (s.sites[0].grid[1])
                    ", "
                    (s.sites[0].grid[0])
                    " · ↓ "
                    (madrid(s.fetched))
                </p>
                <table>
                    <thead>
                        <tr>
                            <th>"Europe/Madrid"</th>
                            <th>"mm / 1 h"</th>
                            <th>
                                (t!(wind))
                                " km/h"
                            </th>
                            <th>"°C"</th>
                        </tr>
                    </thead>
                    <tbody>
                        for h in s.sites[0].hours.iter().filter(|h| h.end > now).take(6) {
                            <tr>
                                <td>(madrid(h.end))</td>
                                <td>(h.mm)</td>
                                <td>(h.gust)</td>
                                <td>(h.temp)</td>
                            </tr>
                        }
                    </tbody>
                </table>
            } else {
                <p>(t!(unknown))</p>
            }
        </section>
    })
}
