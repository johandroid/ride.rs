use crate::t;
use crate::{
    icons::glyph,
    outlook::conditions,
    presentation::{decimal, madrid},
    traffic::{self, Direction, Feed, Marker},
};
use topcoat::context::context;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub(crate) async fn commute(cx: &Cx, code: &'static str) -> Result<impl View> {
    let state = context::<traffic::Corridor>(cx);
    let trip = state.trip.clone().expect("configured corridor");
    let events = state.events.read().await.clone();
    let cameras = state.cameras.read().await.clone();
    let lines = serde_json::to_string(&[&trip.line]).unwrap();
    let feed_list = split_feeds(events, cameras);
    Ok(view! {
        <div class="bar">
            <h1>"Terrassa → Barcelona"</h1>
            <a href=(format!("?lang={code}"))>
                "↻ "
                (t!(reload))
            </a>
        </div>
        conditions(lang: code.to_owned())
        <div class="trip">
            route_map(lines: lines)
            <section class="reports">
                <h2>"C-58  /  B-10"</h2>
                <b>
                    (decimal(trip.km, code))
                    " km · OSRM"
                </b>
                <p>(t!(calculated))</p>
                <p>(t!(nearby))</p>
                <p class="direction">"A · Terrassa → B · Barcelona"</p>
                for (section, feed) in feed_list {
                    reports(section: section, feed: feed)
                }
                <details>
                    <summary>
                        (t!(gps))
                        " · "
                        (trip.line.len())
                    </summary>
                    for (i, (pt, name)) in trip.points.iter().enumerate() {
                        <button
                            class="poi stop"
                            data-coord=(format!("{},{}", pt[0], pt[1]))
                        >
                            <b>(i + 1)</b>
                            <span>
                                (name)
                                <small>
                                    (pt[1])
                                    ", "
                                    (pt[0])
                                </small>
                            </span>
                        </button>
                    }
                </details>
                <a
                    href="https://transit.gencat.cat/ca/informacio-viaria/estat-transit/"
                    target="_blank"
                    rel="noopener noreferrer"
                >
                    "Servei Català de Trànsit ↗"
                </a>
            </section>
        </div>
    })
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Section {
    Nearby,
    Opposite,
    Cameras,
}

pub(crate) fn split_feeds(events: Feed, cameras: Feed) -> [(Section, Feed); 3] {
    let (opposite, relevant): (Vec<_>, Vec<_>) = events
        .entries
        .into_iter()
        .partition(|m| m.direction == Direction::Against);
    let separate = traffic::Feed {
        updated: events.updated,
        failed: events.failed,
        entries: opposite,
        raw: None,
    };
    [
        (
            Section::Nearby,
            traffic::Feed {
                entries: relevant,
                ..events
            },
        ),
        (Section::Opposite, separate),
        (Section::Cameras, cameras),
    ]
}

#[component]
async fn route_map(cx: &Cx, lines: String) -> Result<impl View> {
    Ok(view! {
        <section class="atlas">
            <div
                class="geo"
                data-lines=(lines)
                aria-label=(t!(traffic_map))
                role="region"
            ></div>
            <div class="legend">
                <span class="event">(t!(traffic_now))</span>
                <span class="meteo">(t!(weather_layer))</span>
                <span class="camera">(t!(cams))</span>
                <button class="fit">(t!(full))</button>
            </div>
            <small>
                <a
                    href="https://www.openstreetmap.org/copyright"
                    target="_blank"
                    rel="noopener noreferrer"
                >
                    "© OpenStreetMap contributors · ODbL"
                </a>
                " · Geofabrik 15/12/2026"
            </small>
        </section>
    })
}

#[component]
pub(crate) async fn reports(cx: &Cx, section: Section, feed: Feed) -> Result<impl View> {
    let camera = section == Section::Cameras;
    let opposite = section == Section::Opposite;
    let fresh = feed.fresh(if camera { 86400 } else { 900 });
    Ok(view! {
        <details open=(!opposite)>
            <summary>
                if opposite {
                    (t!(opposite))
                } else if camera {
                    (t!(cams))
                } else {
                    (t!(news))
                }
                if fresh {
                    " · "
                    (feed.entries.len())
                }
            </summary>
            if let Some(ts) = feed.updated {
                <small>
                    (t!(consult))
                    " SCT · "
                    (madrid(ts))
                </small>
            }
            if feed.failed {
                <p class="Caution">(t!(retry))</p>
            }
            if fresh {
                if feed.entries.is_empty() {
                    <p>(t!(empty))</p>
                }
                for marker in &feed.entries {
                    spot(marker: marker, section: section)
                }
                if camera {
                    <small>(t!(capture))</small>
                }
            } else {
                <p>(t!(inactive))</p>
            }
        </details>
    })
}

#[component]
async fn spot(cx: &Cx, marker: &Marker, section: Section) -> Result<impl View> {
    let camera = section == Section::Cameras;
    let opposite = section == Section::Opposite;
    Ok(view! {
        <div class="spot">
            <button
                class=(if camera {
                    "poi camera"
                } else if opposite {
                    "poi opposite"
                } else if marker.direction == Direction::Unclear {
                    "poi event uncertain"
                } else {
                    "poi event"
                })
                data-coord=(format!("{},{}", marker.point[0], marker.point[1]))
            >
                <b>glyph(kind: marker.kind)</b>
                <span>
                    if !camera {
                        <strong class="bearing">
                            match marker.direction {
                                Direction::Along => (t!(along)),
                                Direction::Against => (t!(opposite)),
                                Direction::Both => (t!(both)),
                                Direction::Unclear => (t!(unsure)),
                            }
                        </strong>
                    }
                    (&marker.title)
                    <small>(&marker.detail)</small>
                </span>
            </button>
            if let Some(url) = &marker.url {
                <a target="_blank" rel="noopener noreferrer" href=(url)>
                    (t!(image))
                    " ↗"
                </a>
            }
        </div>
    })
}
