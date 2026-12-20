use crate::t;
use crate::{
    departure,
    icons::glyph,
    overlay::{self, Stretch},
    presentation::{decimal, language, madrid, verdict, weather_reason},
    traffic,
    weather::{self, Snapshot, Window},
};
use domain::{Reason, Risk};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use topcoat::{
    context::context,
    l10n::Locale,
    runtime::{Event, Signal, shard, signal},
};
type Slots = Vec<(i64, Option<Window>)>;
#[shard]
pub(crate) async fn conditions(cx: &Cx, lang: String) -> Result<impl View> {
    if *context::<bool>(cx) {
        return Err(topcoat::router::error::forbidden().into());
    }
    let (code, l) = language(&lang);
    let expanded = signal(cx, || false);
    let now = jiff::Timestamp::now().as_second();
    let base = now - now % 3600;
    let (today, clock) = departure::fields(now);
    let latest = departure::latest(now);
    let day = signal(cx, || today.clone());
    let time = signal(cx, || clock.clone());
    let is_now = signal(cx, || true);
    let date = day.get();
    let selected = if is_now.get() {
        Some(now)
    } else {
        departure::valid(&date, &time.get(), now)
    };
    let start = selected.map_or(0, |ts| ts - ts % 3600);
    let trip = context::<traffic::Corridor>(cx)
        .trip
        .clone()
        .ok_or_else(topcoat::router::error::forbidden)?;
    let snapshot = context::<weather::Shared>(cx).read().await.clone();
    let rows = slots(snapshot.as_ref(), now, start);
    let best = suggest(&rows);
    let cx = cx.with(l.clone());
    Ok(view! {
        <section class="conditions" aria-live="polite">
            picker(
                day: day.clone(),
                time: time.clone(),
                is_now: is_now.clone(),
                now: now
            )
            if selected.is_none() {
                <p role="alert">
                    (t!(invalid_time))
                    " "
                    (t!(range_limit))
                    " · "
                    (madrid(latest))
                </p>
            } else if let (Some(s), Some(w)) = (
                snapshot.as_ref(),
                rows.first().and_then(|(_, w)| w.as_ref()),
            ) {
                summary_panel(w: w, code: code, l: &l)
                metadata(s: s, start: start, base: base, best: best)
                zones(
                    end: start + 7200,
                    segments: overlay::stretches(&trip.line, w),
                    start: start,
                    fetched: s.fetched,
                    code: code,
                    l: &l
                )
                <button
                    class="wxexpand"
                    :aria-expanded=$(if expanded.get() { "true" } else { "false" })
                    @click=$(|_e| expanded.toggle())
                >
                    $(if expanded.get() { "▾ " } else { "▸ " })
                    (t!(hourly))
                    " · "
                    (t!(by_town))
                </button>
                <div :hidden=$(!expanded.get())>
                    <p>
                        (t!(period))
                        " "
                        (t!(wx_policy))
                    </p>
                    hourly(
                        rows: &rows,
                        now: now,
                        best: best,
                        day: day,
                        time: time,
                        is_now: is_now,
                        code: code,
                        l: &l
                    )
                    measurements(w: w, code: code, start: start)
                    <a href="https://creativecommons.org/licenses/by/4.0/">
                        "Open-Meteo · CC BY 4.0"
                    </a>
                </div>
            } else {
                <p>(t!(no_forecast))</p>
            }
        </section>
    })
}

fn slots(data: Option<&Snapshot>, now: i64, start: i64) -> Slots {
    let latest = departure::latest(now);
    let base = now - now % 3600;
    let window = |ts: i64| {
        if (base..=latest).contains(&ts) {
            data?.window(now, ts)
        } else {
            None
        }
    };
    (0..6)
        .take_while(|i| start + i * 3600 <= latest)
        .map(|i| {
            let ts = start.saturating_add(i * 3600);
            (ts, window(ts))
        })
        .collect()
}
fn suggest(rows: &Slots) -> Option<i64> {
    rows.iter()
        .filter_map(|(ts, w)| w.as_ref().filter(|v| v.bike == Risk::Go).map(|v| (*ts, v)))
        .min_by_key(|(_, v)| (v.chance, (v.gust * 10.) as u32))
        .map(|(ts, _)| ts)
}
fn weather_icon(reason: Reason) -> &'static str {
    match reason {
        Reason::Rain | Reason::Probability => "rain",
        Reason::Cold => "cold",
        Reason::Snow | Reason::IceRisk => "snow",
        Reason::Visibility => "fog",
        Reason::Storm => "storm",
        Reason::Wind => "wind",
        _ => "alert",
    }
}

#[component]
async fn picker(
    cx: &Cx,
    day: Signal<String>,
    time: Signal<String>,
    is_now: Signal<bool>,
    now: i64,
) -> Result<impl View> {
    let (today, clock) = departure::fields(now);
    let latest = departure::latest(now);
    let (last_day, last_time) = departure::fields(latest);
    let date = day.get();
    let min_clock = if date == today {
        clock.clone()
    } else {
        "00:00".to_string()
    };
    let max_clock = if date == last_day {
        last_time.clone()
    } else {
        "23:59".to_string()
    };
    Ok(view! {
        <div class="wxhead">
            <h3>(t!(outlook))</h3>
            <div class="departure">
                <div>
                    <b>(t!(forecast_time))</b>
                    <small>(t!(fivedays))</small>
                </div>
                <div class="pickers">
                    <button
                        aria-pressed=(if is_now.get() { "true" } else { "false" })
                        @click=$(|_e| {
                            day.set(today);
                            time.set(clock);
                            is_now.set(true);
                        })
                    >
                        (t!(present))
                    </button>
                    <label>
                        (t!(day))
                        <input
                            type="date"
                            required=(true)
                            min=(&today)
                            max=(&last_day)
                            :value=$(day.get())
                            @change=$(|e: Event| {
                                day.set(e.target.value);
                                is_now.set(false);
                            })
                        >
                    </label>
                    <label>
                        (t!(hour))
                        <input
                            type="time"
                            required=(true)
                            step="60"
                            min=(min_clock)
                            max=(max_clock)
                            :value=$(time.get())
                            @change=$(|e: Event| {
                                time.set(e.target.value);
                                is_now.set(false);
                            })
                        >
                    </label>
                </div>
            </div>
        </div>
    })
}

#[component]
async fn summary_panel(cx: &Cx, w: &Window, code: &'static str, l: &Locale) -> Result<impl View> {
    Ok(view! {
        <div class="wxbody">
            <div>
                <small>(t!(bike))</small>
                <h2 class=(format!("{:?}", w.bike))>(verdict(w.bike, l))</h2>
                <p>
                    (weather_reason(w.reason, l))
                    if w.reason != Reason::Clear {
                        " · "
                        (weather::PLACES[w.worst].0)
                    }
                </p>
                <b>
                    (t!(car))
                    " · "
                    <span class=(format!("{:?}", w.car))>(verdict(w.car, l))</span>
                </b>
            </div>
            <div class="metrics">
                <div>
                    <small>(t!(temperature))</small>
                    <b>
                        (decimal(w.low, code))
                        " – "
                        (decimal(w.high, code))
                        " °C"
                    </b>
                </div>
                <div>
                    <small>(t!(rain_peak))</small>
                    <b>
                        (decimal(w.rain, code))
                        " mm"
                    </b>
                </div>
                <div>
                    <small>(t!(chance_peak))</small>
                    <b>
                        (w.chance)
                        " %"
                    </b>
                </div>
                <div>
                    <small>(t!(gust_peak))</small>
                    <b>
                        (decimal(w.gust, code))
                        " km/h"
                    </b>
                </div>
            </div>
        </div>
    })
}

#[component]
async fn metadata(
    cx: &Cx,
    s: &Snapshot,
    start: i64,
    base: i64,
    best: Option<i64>,
) -> Result<impl View> {
    Ok(view! {
        <div class="wxmeta">
            <b>
                if let Some(ts) = best {
                    (t!(suggest))
                    " · "
                    if ts == base {
                        (t!(present))
                    } else {
                        (madrid(ts))
                    }
                } else {
                    (t!(no_hour))
                }
            </b>
            <small>
                (madrid(start))
                " – "
                (madrid(start + 7200))
                " · "
                (s.sites.len())
                " "
                (t!(towns))
                " · "
                (s.grids())
                " "
                (t!(grids))
            </small>
            <small>
                <a
                    href="https://open-meteo.com/"
                    target="_blank"
                    rel="noopener noreferrer"
                >
                    "Open-Meteo ↗"
                </a>
                " · "
                (t!(consult))
                " "
                (madrid(s.fetched))
            </small>
        </div>
        <p>
            (t!(wx_only))
            if start > base {
                " · "
                <strong>(t!(current_traffic))</strong>
            }
        </p>
    })
}

#[component]
pub(crate) async fn zones(
    cx: &Cx,
    segments: Vec<Stretch>,
    end: i64,
    start: i64,
    fetched: i64,
    code: &'static str,
    l: &Locale,
) -> Result<impl View> {
    Ok(view! {
        <div class="zones" data-hour=(start) data-forecast=(fetched)>
            if !segments.is_empty() {
                <details>
                    <summary>
                        (t!(forecast_zones))
                        " · "
                        (segments.len())
                    </summary>
                    for segment in segments {
                        <button
                            class=(format!("poi meteo {:?}", segment.risk))
                            data-coord=(format!(
                                "{},{}",
                                segment.anchor[0],
                                segment.anchor[1],
                            ))
                            data-span=(format!("{},{}", segment.first, segment.last))
                        >
                            <b>glyph(kind: weather_icon(segment.reason))</b>
                            <span>
                                (weather_reason(segment.reason, l))
                                " · "
                                (verdict(segment.risk, l))
                                <small>
                                    (segment
                                        .places
                                        .iter()
                                        .map(|&i| weather::PLACES[i].0)
                                        .collect::<Vec<_>>()
                                        .join(" · "))
                                </small>
                                <small>
                                    (decimal(segment.mm, code))
                                    " mm · "
                                    (segment.chance)
                                    " % · "
                                    (decimal(segment.gust, code))
                                    " km/h · mín. "
                                    (decimal(segment.temp, code))
                                    " °C"
                                </small>
                                <small>
                                    (t!(forecast_zones))
                                    " · Open-Meteo · "
                                    (madrid(start))
                                    " – "
                                    (madrid(end))
                                </small>
                            </span>
                        </button>
                    }
                </details>
            }
        </div>
    })
}

#[component]
async fn hourly(
    cx: &Cx,
    rows: &Slots,
    now: i64,
    best: Option<i64>,
    day: Signal<String>,
    time: Signal<String>,
    is_now: Signal<bool>,
    code: &'static str,
    l: &Locale,
) -> Result<impl View> {
    let base = now - now % 3600;
    Ok(view! {
        <div class="wxslots">
            #[key(ts)]
            for &(ts, ref v) in rows {
                let (date_value, time_value) = departure::fields(
                    if ts == base { now } else { ts },
                );
                let reset = ts == base;
                <button
                    class=(if Some(ts) == best { "pick" } else { "" })
                    @click=$(|_e| {
                        day.set(date_value);
                        time.set(time_value);
                        is_now.set(reset);
                    })
                >
                    if ts == base {
                        (t!(present))
                    } else {
                        (madrid(ts))
                    }
                    if let Some(item) = v {
                        <b>(verdict(item.bike, l))</b>
                        <small>
                            (decimal(item.rain, code))
                            " mm · "
                            (decimal(item.gust, code))
                            " km/h"
                        </small>
                    } else {
                        <b>(t!(missing))</b>
                    }
                </button>
            }
        </div>
    })
}

#[component]
async fn measurements(cx: &Cx, w: &Window, code: &'static str, start: i64) -> Result<impl View> {
    Ok(view! {
        <div class="wxtable">
            <table>
                <thead>
                    <tr>
                        <th>(t!(locality))</th>
                        <th>(t!(hour))</th>
                        <th>"°C"</th>
                        <th>"mm"</th>
                        <th>"%"</th>
                        <th>
                            (t!(wind))
                            " km/h"
                        </th>
                    </tr>
                </thead>
                <tbody>
                    for (i, h) in w.values.iter().enumerate() {
                        <tr>
                            <th>(weather::PLACES[i / 2].0)</th>
                            <td>(madrid(start + (i % 2 + 1) as i64 * 3600))</td>
                            <td>(decimal(h.temp, code))</td>
                            <td>(decimal(h.mm, code))</td>
                            <td>(h.chance)</td>
                            <td>(decimal(h.gust, code))</td>
                        </tr>
                    }
                </tbody>
            </table>
        </div>
    })
}
