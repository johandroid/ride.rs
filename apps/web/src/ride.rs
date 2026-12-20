use crate::t;
use crate::{
    corridor::{reports, split_feeds},
    departure,
    icons::glyph,
    nature::{condition, scenery, symbol},
    outlook::zones,
    overlay,
    presentation::{language, madrid, weather_reason},
    roads::{self, Leg, PUBLIC},
    schedule::*,
    traffic::{self, Feed},
    weather::{self, PLACES},
};
use domain::{Reason, Risk};
use std::sync::{Arc, LazyLock};
use topcoat::l10n::Locale;
use topcoat::{
    Result,
    context::{Cx, context},
    runtime::{Event, Signal, shard, signal},
    view::{View, component, view},
};

#[component]
pub async fn home_screen(cx: &Cx, code: &'static str) -> Result<impl View> {
    let points = signal(cx, String::new);
    Ok(view! {
        <header class="mast">
            <a
                class="wordmark"
                href=(format!("?lang={code}"))
                aria-label="Ride.rs on the storm"
            >
                <svg viewBox="0 0 49 36" width="44" aria-hidden="true">
                    <path
                        fill="currentColor"
                        d="M1 22h12l-2-3H0l1-3h10l2-3H4l2-3h10C22-2 44-1 48 16H27l6 7h15l-3 9H21L9 26H1z"
                    />
                    <path
                        d="M21 12q5-7 14-6"
                        fill="none"
                        stroke="#101c29"
                        stroke-width="2.5"
                    />
                </svg>
                <span>
                    "Ride.rs "
                    <b>"on the storm"</b>
                </span>
            </a>
            <button class="choose" commandfor="gps" command="show-modal">
                <span id="label-route">"Terrassa　⇄　Barcelona"</span>
                "　⌄"
            </button>
            <div class="tools">
                <button class="locale" popovertarget="languages" aria-label=(t!(lang))>
                    (code.to_uppercase())
                </button>
                <nav popover="auto" id="languages" aria-label=(t!(lang))>
                    for (short, name) in [
                        ("es", "Español"),
                        ("en", "English"),
                        ("ca", "Català"),
                        ("da", "Dansk"),
                        ("pt", "Português"),
                        ("fi", "Suomi"),
                    ] {
                        <a
                            lang=(short)
                            href=(format!("?lang={short}"))
                            aria-current=(if code == short { "true" } else { "false" })
                        >
                            (name)
                        </a>
                    }
                </nav>
                <label class="pause">
                    <input type="checkbox" aria-label=(t!(pause_fx))>
                    <span></span>
                </label>
                <label class="theme">
                    <input type="checkbox" aria-label=(t!(light_mode))>
                    glyph(kind: "sun")
                    glyph(kind: "moon")
                </label>
                <button class="mint" commandfor="week" command="show-modal">
                    glyph(kind: "calendar")
                    (t!(week_open))
                </button>
            </div>
        </header>
        <main class="ride">
            <input
                id="points"
                type="hidden"
                @input=$(|e: Event| points.set(e.target.value))
            >
            ride(points: $(points.get()), lang: code.to_owned())
            <footer>
                <span>
                    "Ride.rs on the storm · "
                    (t!(bike))
                    " · Europe/Madrid"
                </span>
                <a href=(format!("?view=classic&lang={code}"))>
                    (t!(advanced))
                    " · "
                    (t!(car))
                </a>
            </footer>
        </main>
        editor()
    })
}

#[component]
async fn editor(cx: &Cx) -> Result<impl View> {
    let defaults = PUBLIC.map(|[x, y]| format!("{y}, {x}"));
    Ok(view! {
        <dialog id="gps" aria-labelledby="edit-title">
            <button
                class="close"
                commandfor="gps"
                command="close"
                aria-label=(t!(close_dialog))
            >
                "×"
            </button>
            <h2 id="edit-title">(t!(choose_trip))</h2>
            <form
                id="locations"
                data-my-start=(t!(my_start))
                data-my-end=(t!(my_end))
                data-invalid=(t!(coords_tip))
                data-blocked=(t!(blocked))
                data-deleted=(t!(deleted))
                data-failed=(t!(store_failed))
                data-disabled=(t!(store_disabled))
                data-saved=(t!(saved_route))
                autocomplete="off"
                method="dialog"
            >
                <div>
                    <div id="pinmap" aria-label=(t!(pin_map))></div>
                    <small>"© OpenStreetMap · ODbL · Terrassa – Barcelona"</small>
                    <p>(t!(pin_help))</p>
                </div>
                <div>
                    <div class="pair">
                        <label>
                            <input type="radio" name="pin" value="0" checked=(true)>
                            (t!(move_a))
                        </label>
                        <label>
                            <input type="radio" name="pin" value="1">
                            (t!(move_b))
                        </label>
                        <button type="button" id="flip" aria-label=(t!(reverse))>
                            "⇄"
                        </button>
                    </div>
                    for i in 0..2 {
                        <label class="field">
                            if i == 0 {
                                "A · "
                                (t!(from))
                            } else {
                                "B · "
                                (t!(to))
                            }
                            <select class="place-choice">
                                <option value=(&defaults[0]) selected=(i == 0)>
                                    "Terrassa · Av. del Vallès"
                                </option>
                                <option value=(&defaults[1]) selected=(i == 1)>
                                    "Barcelona · C. de Pallars"
                                </option>
                                <option value="">(t!(pin_point))</option>
                            </select>
                        </label>
                        <input
                            required=(true)
                            class="coord"
                            maxlength="50"
                            aria-label=(if i == 0 {
                                t!(from).resolve(cx)
                            } else {
                                t!(to).resolve(cx)
                            })
                            value=(&defaults[i])
                        >
                    }
                    <label class="remember">
                        <input type="checkbox" id="remember">
                        (t!(remember_points))
                    </label>
                    <small>(t!(privacy_note))</small>
                    <p id="storage-msg" role="status"></p>
                    <button class="mint" type="submit">(t!(calc_round))</button>
                    <button type="button" id="reset-route">(t!(reset_public))</button>
                    <button type="button" id="forget">(t!(forget_points))</button>
                </div>
            </form>
        </dialog>
    })
}

static DEFAULT: LazyLock<Arc<[Leg; 2]>> =
    LazyLock::new(|| Arc::new(roads::both(PUBLIC[0], PUBLIC[1]).expect("public road graph")));
static CAPACITY: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(3);
async fn routes(input: &str) -> Option<Arc<[Leg; 2]>> {
    if input.is_empty() {
        return Some(DEFAULT.clone());
    }
    let [a, b] = parse_points(input)?;
    let permit = CAPACITY.try_acquire().ok()?;
    tokio::task::spawn_blocking(move || {
        let _hold = permit;
        roads::both(a, b).map(Arc::new)
    })
    .await
    .ok()?
}
fn feed(mut feed: Feed, cam: bool, leg: &Leg) -> Feed {
    if let Some(xml) = feed.raw.take() {
        if let Some(entries) = traffic::parse(&xml, cam, &leg.line) {
            feed.entries = entries
        } else {
            feed.failed = true;
            feed.updated = None;
            feed.entries.clear()
        }
    }
    feed
}
fn range(period: &Period, l: &Locale) -> String {
    period.range().unwrap_or_else(|| {
        {
            if period.passed {
                t!(past).resolve_in(l)
            } else if period.missing {
                t!(no_data).resolve_in(l)
            } else if period
                .problem
                .is_some_and(|(_, risk, _)| risk == Risk::Caution)
            {
                t!(caution).resolve_in(l)
            } else {
                t!(bad_time).resolve_in(l)
            }
        }
        .to_string()
    })
}

fn advice(periods: &[Period; 2], closed: bool, l: &Locale) -> (String, String) {
    if closed {
        return (
            t!(closure).resolve_in(l).to_string(),
            t!(check_traffic).resolve_in(l).to_string(),
        );
    }
    if periods.iter().all(|p| p.passed) {
        return (
            t!(finished).resolve_in(l).to_string(),
            t!(tomorrow).resolve_in(l).to_string(),
        );
    }
    if let Some(idx) = periods.iter().position(|p| !p.passed && p.best.is_none()) {
        return (
            (if idx == 0 {
                t!(outbound).resolve_in(l)
            } else {
                t!(inbound).resolve_in(l)
            })
            .to_string(),
            range(&periods[idx], l),
        );
    }
    for i in [1, 0] {
        if let Some((a, _)) = periods[i].best
            && (a > WINDOWS[i].0 || periods[0].passed)
        {
            let title = if i == 1 {
                t!(return_after).resolve_in(l)
            } else {
                t!(leave_after).resolve_in(l)
            };
            return (
                title.to_string(),
                format!("{} {}", t!(from_time).resolve_in(l), clock(a)),
            );
        }
    }
    if periods.iter().any(|p| p.missing) {
        return (
            t!(partial).resolve_in(l).to_string(),
            t!(check_hours).resolve_in(l).to_string(),
        );
    }
    if periods.iter().any(|p| p.problem.is_some()) {
        return (
            t!(choose_care).resolve_in(l).to_string(),
            t!(departure_time).resolve_in(l).to_string(),
        );
    }
    (
        t!(favourable).resolve_in(l).to_string(),
        t!(both_trips).resolve_in(l).to_string(),
    )
}
fn current_hour(now: i64) -> usize {
    departure::fields(now).1[..2].parse().expect("local hour")
}

#[shard]
async fn ride(cx: &Cx, points: String, lang: String) -> Result<impl View> {
    let demo = *context::<bool>(cx);
    let now = if demo {
        departure::instant("2026-12-14", "06:00").unwrap()
    } else {
        jiff::Timestamp::now().as_second()
    };
    let hour = if demo { 16 } else { current_hour(now) };
    let selected = signal(cx, || hour);
    let back = signal(cx, || !(6..12).contains(&hour));
    let journey = routes(&points).await;
    let (code, l) = language(&lang);
    let cx = cx.with(l);
    Ok(view! {
        if let Some(pair) = journey {
            summary(
                lang: code,
                pair: pair,
                now: now,
                selected: selected,
                back: back,
                custom: !points.is_empty()
            )
        } else {
            <section class="noroute" role="alert">
                <h1>(t!(no_route))</h1>
                <p>(t!(route_help))</p>
                <button commandfor="gps" command="show-modal">
                    (t!(change_points))
                </button>
            </section>
        }
    })
}

#[component]
async fn summary(
    cx: &Cx,
    lang: &'static str,
    pair: Arc<[Leg; 2]>,
    now: i64,
    selected: Signal<usize>,
    back: Signal<bool>,
    custom: bool,
) -> Result<impl View> {
    let demo = *context::<bool>(cx);
    let index = selected.get().min(8 * 24 - 1);
    let dir = usize::from(back.get());
    let day = index / 24;
    let first_hour = if day == 0 { current_hour(now) } else { 0 };
    let h = (index % 24).max(first_hour);
    let date = date_at(now, day as i32);
    let data = if demo {
        Some(scenario(now))
    } else {
        context::<weather::Shared>(cx).read().await.clone()
    };
    let (code, l) = language(lang);
    let days = day_names(&l);
    let directions = [t!(outbound).resolve_in(&l), t!(inbound).resolve_in(&l)];
    let state = context::<traffic::Corridor>(cx);
    let leg = &pair[dir];
    let mut events = feed(state.events.read().await.clone(), false, leg);
    let mut cameras = feed(state.cameras.read().await.clone(), true, leg);
    if demo {
        for (f, n, kind, title) in [
            (&mut events, 3, "queue", t!(demo_queue).resolve_in(&l)),
            (&mut cameras, 2, "camera", t!(demo_camera).resolve_in(&l)),
        ] {
            f.updated = Some(jiff::Timestamp::now().as_second());
            f.entries.push(traffic::Marker {
                kind,
                title: title.to_string(),
                direction: traffic::Direction::Unclear,
                point: leg.line[leg.line.len() / n],
                detail: t!(demo_notice).resolve_in(&l).to_string(),
                url: (kind == "camera").then(|| {
                    "https://transit.gencat.cat/ca/informacio-viaria/estat-transit/".into()
                }),
            });
        }
    }
    let closed = day == 0
        && events.fresh(900)
        && events
            .entries
            .iter()
            .any(|e| e.kind == "closed" && e.direction != traffic::Direction::Against);
    let feeds = split_feeds(events, cameras);
    let calendar = Calendar {
        now,
        data: data.as_ref(),
        coverage: pair.each_ref().map(Coverage::new),
    };
    let week = calendar.week();
    let periods = [0, 1].map(|i| calendar.leg(date, i));
    let reading = calendar.at(date, h as u32 * 60, dir);
    let (title, action) = advice(&periods, closed, &l);
    let from = if custom { "A" } else { "Terrassa" };
    let to = if custom { "B" } else { "Barcelona" };
    let labels = [format!("{from} → {to}"), format!("{to} → {from}")];
    let slots: Vec<_> = (0..24).map(|i| calendar.at(date, i * 60, dir)).collect();
    let mut warnings = Vec::new();
    for (i, w) in slots.iter().enumerate() {
        if let Some(w) = w
            && w.risk != Risk::Go
        {
            if let Some((_, end, r)) = warnings.last_mut()
                && *end == i
                && *r == w.reason
            {
                *end += 1;
            } else {
                warnings.push((i, i + 1, w.reason));
            }
        }
    }
    let head = warnings
        .iter()
        .take(3)
        .map(|(a, b, r)| format!("{} {a:02}–{b:02} h", weather_reason(*r, &l)))
        .collect::<Vec<_>>()
        .join(" · ");
    let geometry = serde_json::to_string(&[&leg.line]).unwrap();
    let lines = if dir == 0 { "out" } else { "return" };
    let segments = reading
        .as_ref()
        .map(|w| overlay::group(&leg.line, &w.values))
        .unwrap_or_default();
    let distance = leg.distance;
    let offsets = leg.offsets;
    Ok(view! {
        <div
            class=(if closed || periods.iter().any(|p| !p.passed && p.best.is_none()) {
                "forecast adverse"
            } else {
                "forecast"
            })
            data-hour=(h)
            data-day=(day)
        >
            scenery(reading: reading.as_ref(), hour: h)
            <div class="brief">
                <button class="date" commandfor="week" command="show-modal">
                    glyph(kind: "calendar")
                    (format!(
                        "{} {:02}/{:02}",
                        days[weekday(date)],
                        date.day(),
                        date.month(),
                    ))
                    "　⌄"
                </button>
                if demo {
                    <span class="demo">(t!(demo))</span>
                }
                <h1>
                    (title)
                    <em>(action)</em>
                </h1>
                <p>
                    if !head.is_empty() {
                        (head)
                    } else if reading.is_none() {
                        (t!(incomplete))
                    } else {
                        (t!(quiet))
                    }
                </p>
                if let Some(w) = &reading {
                    <div class="temp">
                        glyph(kind: symbol(w, h))
                        <b>(format!("{:.0}°", w.temp))</b>
                        <span>
                            (condition(w, h, &l))
                            <small>
                                (format!("{} · {h:02}:00", PLACES[w.area].0))
                            </small>
                        </span>
                    </div>
                }
            </div>
            <div class="trip" data-direction=(lines)>
                <section class="legs">
                    for i in 0..2 {
                        <button
                            class="leg"
                            aria-pressed=(if dir == i { "true" } else { "false" })
                            @click=$(|_e| back.set(i == 1))
                        >
                            <span>
                                <b>
                                    (if i == 0 { "↗ " } else { "↙ " })
                                    (&*directions[i])
                                </b>
                                (&labels[i])
                                <small>
                                    (if i == 0 { "07:30–09:30" } else { "16:00–20:00" })
                                </small>
                            </span>
                            <strong
                                class=(if periods[i].best.is_some() {
                                    "Go"
                                } else {
                                    "warning"
                                })
                            >
                                (range(&periods[i], &l))
                            </strong>
                            if let Some((minute, _, reason)) = periods[i].problem {
                                <span>
                                    (weather_reason(reason, &l))
                                    " · "
                                    (clock(minute))
                                </span>
                            }
                            if periods[i].missing {
                                <span>(t!(missing_part))</span>
                            } else if !periods[i].passed && periods[i].problem.is_none() {
                                <span>(t!(good_period))</span>
                            }
                        </button>
                    }
                    <button class="edit" commandfor="gps" command="show-modal">
                        "⌖　"
                        (t!(edit_map))
                        "　›"
                    </button>
                </section>
                <section class="atlas">
                    <div
                        class="geo"
                        data-lines=(geometry)
                        role="region"
                        aria-label=(t!(route_alerts))
                    ></div>
                    <div class="layers">
                        for (layer, name, icon) in [
                            ("meteo", t!(weather_layer).resolve_in(&l), "rain"),
                            ("event", t!(traffic_layer).resolve_in(&l), "alert"),
                            ("camera", t!(cams).resolve_in(&l), "camera"),
                        ] {
                            <label>
                                <input type="checkbox" checked=(true) data-layer=(layer)>
                                glyph(kind: icon)
                                (name)
                            </label>
                        }
                    </div>
                    <button class="fit" aria-label=(t!(center_map))>"⌖"</button>
                    <button class="expand" aria-label=(t!(expand_map))>"⛶"</button>
                    <div class="mapfoot">
                        <b>(format!("{} · {:.1} km", directions[dir], distance))</b>
                        <a
                            target="_blank"
                            rel="noopener noreferrer"
                            href="https://www.openstreetmap.org/copyright"
                        >
                            "© OpenStreetMap"
                        </a>
                        <button commandfor="reports" command="show-modal">
                            (t!(map_details))
                            "　›"
                        </button>
                    </div>
                </section>
                <dialog id="reports" class="reports" aria-label=(t!(map_details))>
                    <button
                        class="close"
                        commandfor="reports"
                        command="close"
                        aria-label=(t!(close_dialog))
                    >
                        "×"
                    </button>
                    <h2>(t!(map_details))</h2>
                    <p>
                        (&labels[dir])
                        " · "
                        (format!("{h:02}:00"))
                    </p>
                    <div class="conditions">
                        if let (Some(s), Some(w)) = (&data, &reading) {
                            zones(
                                segments: segments,
                                start: w.start,
                                end: w.start + 3600,
                                fetched: s.fetched,
                                code: code,
                                l: &l
                            )
                            if w.risk == Risk::Go {
                                <p>(t!(no_alerts))</p>
                            }
                        } else {
                            <p>(t!(no_coverage))</p>
                        }
                    </div>
                    <p>(t!(traffic_note))</p>
                    for (section, feed) in feeds {
                        reports(section: section, feed: feed)
                    }
                    <a
                        href="https://transit.gencat.cat/ca/informacio-viaria/estat-transit/"
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        "Servei Català de Trànsit ↗"
                    </a>
                </dialog>
            </div>
            <div class="strip">
                <div class="row-title">
                    <h2>(t!(by_hour))</h2>
                    <span class="key">
                        "● "
                        (t!(go))
                        "　"
                        <span class="Caution">
                            "● "
                            (t!(caution))
                            "　"
                        </span>
                        <span class="Avoid">
                            "● "
                            (t!(bad_time))
                        </span>
                    </span>
                    <button type="button" class="earlier" aria-label=(t!(earlier))>
                        "‹"
                    </button>
                    <span class="range">"–"</span>
                    <button type="button" class="later" aria-label=(t!(later))>
                        "›"
                    </button>
                </div>
                <div class="track" data-first=(first_hour)>
                    for (i, slot) in slots.iter().enumerate().skip(first_hour) {
                        let next_back = match i {
                            6..=11 => false,
                            16..=23 | 0..=4 => true,
                            _ => dir == 1,
                        };
                        <button
                            class=(format!(
                                "slot {:?}",
                                slot.as_ref().map_or(Risk::Unknown, |w| w.risk),
                            ))
                            data-slot=(i)
                            aria-pressed=(if i == h { "true" } else { "false" })
                            @click=$(|_e| {
                                selected.set(day * 24 + i);
                                back.set(next_back);
                            })
                        >
                            (format!("{i:02}:00"))
                            if let Some(w) = slot {
                                <span class=(symbol(w, i))>glyph(kind: symbol(w, i))</span>
                                <b>(format!("{:.0}°", w.temp))</b>
                                <span class="sr">
                                    if w.risk == Risk::Go {
                                        (t!(go))
                                    } else if w.risk == Risk::Caution {
                                        (t!(caution))
                                    } else {
                                        (t!(bad_time))
                                    }
                                </span>
                            } else {
                                <span>"–"</span>
                                <small>"—"</small>
                            }
                        </button>
                    }
                </div>
                <div class="metrics-line" aria-live="polite">
                    <b>
                        (format!("{} · {h:02}:00–{:02}:00", directions[dir], h + 1))
                    </b>
                    if let Some(w) = &reading {
                        <b class=(format!("{:?}", w.risk))>
                            if w.risk == Risk::Go {
                                (t!(go))
                            } else if w.risk == Risk::Caution {
                                (t!(caution))
                            } else {
                                (t!(bad_time))
                            }
                        </b>
                        if w.reason != Reason::Clear {
                            <span>(weather_reason(w.reason, &l))</span>
                        }
                        <span>(format!("{} mm · {} %", w.mm, w.chance))</span>
                        <span>
                            (t!(wind))
                            (format!(" {:.0} km/h", w.gust))
                        </span>
                    } else {
                        <span>(t!(no_hour_data))</span>
                    }
                </div>
                if !warnings.is_empty() {
                    <details>
                        <summary>
                            (t!(attention))
                            " · "
                            (warnings.len())
                        </summary>
                        for (a, b, r) in warnings {
                            <p>
                                (format!("{a:02}:00–{b:02}:00 · "))
                                (weather_reason(r, &l))
                            </p>
                        }
                    </details>
                }
                <small class="note">
                    if demo {
                        (t!(demo_feeds))
                        " · "
                    } else if let Some(s) = &data {
                        <a
                            href="https://open-meteo.com/"
                            target="_blank"
                            rel="noopener noreferrer"
                        >
                            "Open-Meteo"
                        </a>
                        <a
                            href="https://creativecommons.org/licenses/by/4.0/"
                            target="_blank"
                            rel="noopener noreferrer"
                        >
                            "CC BY 4.0"
                        </a>
                        " · "
                        (t!(consult))
                        " "
                        (madrid(s.fetched))
                        " · "
                    } else {
                        (t!(unavailable_wx))
                        " · "
                    }
                    (t!(road_distance))
                    " "
                    (format!("{:.0} m / {:.0} m", offsets[0] * 1000., offsets[1] * 1000.))
                </small>
                <details>
                    <summary>(t!(how))</summary>
                    <p>(t!(timing))</p>
                    <p>(t!(limits))</p>
                    <p>(t!(wx_policy))</p>
                    <a
                        href="https://www.openstreetmap.org/copyright"
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        "© OpenStreetMap contributors"
                    </a>
                    <a
                        href="https://opendatacommons.org/licenses/odbl/1-0/"
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        "ODbL 1.0"
                    </a>
                    <a href="/roads.bin" download="roads.bin">"↓ roads.bin"</a>
                </details>
            </div>
            weekly(week: week, selected: selected.clone(), h: h, l: &l)
        </div>
    })
}

fn weekly_score(offset: i32, date: jiff::civil::Date, periods: &[Period; 2]) -> Option<u32> {
    if offset < 0 || weekday(date) >= 5 || periods.iter().any(|p| p.missing) {
        return None;
    }
    periods
        .iter()
        .map(|p| p.best.map(|(start, end)| end - start))
        .sum()
}

fn day_names(l: &Locale) -> [String; 7] {
    [
        t!(monday).resolve_in(l).to_string(),
        t!(tuesday).resolve_in(l).to_string(),
        t!(wednesday).resolve_in(l).to_string(),
        t!(thursday).resolve_in(l).to_string(),
        t!(friday).resolve_in(l).to_string(),
        t!(saturday).resolve_in(l).to_string(),
        t!(sunday).resolve_in(l).to_string(),
    ]
}

#[component]
async fn weekly(
    cx: &Cx,
    week: Week,
    selected: Signal<usize>,
    h: usize,
    l: &Locale,
) -> Result<impl View> {
    let days = day_names(l);
    let best = week
        .iter()
        .filter_map(|(offset, d, p)| weekly_score(*offset, *d, p))
        .max();
    Ok(view! {
        <dialog id="week" aria-label=(t!(week_title))>
            <button
                class="close"
                commandfor="week"
                command="close"
                aria-label=(t!(close_dialog))
            >
                "×"
            </button>
            <h2>(t!(week_title))</h2>
            <p>(t!(week_blurb))</p>
            <div class="weekline">
                <span>(t!(week_day))</span>
                <b>(t!(outbound))</b>
                <b>(t!(inbound))</b>
            </div>
            for (offset, d, p) in week {
                if weekday(d) == 0 && offset > 0 {
                    <h3>(t!(next_week))</h3>
                }
                let index = offset.max(0) as usize;
                let top = best.is_some() && weekly_score(offset, d, &p) == best;
                <button
                    class="weekline"
                    disabled=(offset < 0)
                    commandfor="week"
                    command="close"
                    @click=$(|_e| selected.set(index * 24 + h))
                >
                    <span>
                        (&days[weekday(d)])
                        " "
                        (d.day())
                        if top {
                            <small>
                                "★ "
                                (t!(top_day))
                            </small>
                        } else if weekday(d) >= 5 {
                            <small>(t!(leisure))</small>
                        }
                    </span>
                    for slot in &p {
                        <b class=(if slot.best.is_some() { "Go" } else { "" })>
                            (range(slot, l))
                        </b>
                    }
                </button>
            }
        </dialog>
    })
}

#[test]
fn only_complete_workdays_can_win() {
    let now = departure::instant("2026-12-14", "06:00").unwrap();
    let snapshot = scenario(now);
    let calendar = Calendar {
        now,
        data: Some(&snapshot),
        coverage: DEFAULT.each_ref().map(Coverage::new),
    };
    let week = calendar.week();
    let score = |i: usize| weekly_score(week[i].0, week[i].1, &week[i].2);
    assert_eq!(score(1), Some(360));
    assert!(score(0) < score(1));
    assert_eq!(score(2), None);
    assert_eq!(score(6), None);
}
