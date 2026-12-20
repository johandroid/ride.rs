use crate::t;
use crate::{
    fixture::{NAMES, Report, report},
    presentation::{decimal, explanation, language, verdict},
};
use domain::{Policy, Reason, Risk};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use topcoat::{
    asset::asset,
    context::context,
    l10n::Locale,
    runtime::{Event, Signal, shard, signal},
};
#[shard]
pub(crate) async fn dashboard(cx: &Cx, lang: String) -> Result<impl View> {
    if !*context::<bool>(cx) {
        return Err(topcoat::router::error::forbidden().into());
    }
    let (code, l) = language(&lang);
    let car = signal(cx, || false);
    let rev = signal(cx, || false);
    let route = signal(cx, || 0usize);
    let date = signal(cx, || "0".to_string());
    let hour = signal(cx, || "7".to_string());
    let threshold = signal(cx, || "35".to_string());
    let (c, b) = (car.get(), rev.get());
    let d = date.get().parse::<usize>().unwrap_or_default().min(4);
    let h = hour.get().parse::<usize>().unwrap_or(7).min(22);
    let k = route.get().min(2);
    let policy = Policy {
        bike: threshold.get().parse::<u32>().unwrap_or(35).clamp(20, 35) as f64,
        ..Policy::default()
    };
    let calc = move |i, day, time| report(i, day, time, c, b, policy);
    let results = [0, 1, 2].map(|i| calc(i, d, h));
    let r = calc(k, d, h);
    let cx = cx.with(l.clone());
    Ok(view! {
        controls(car: car, rev: rev, date: date.clone(), hour: hour.clone())
        <div class="grid">
            routes(route: route, results: &results, k: k, h: h, code: code, l: &l)
            schematic(selected: k, reverse: b, gust: r.gust, reason: r.reason)
        </div>
        <div class="lower">
            hours(
                hour: hour,
                h: h,
                items: (0..6).map(|i| calc(k, d, h.min(17) + i)).collect::<Vec<_>>(),
                code: code,
                l: &l
            )
            week(
                date: date,
                threshold: threshold,
                d: d,
                days: (0..5)
                    .map(|i| [7, 17].map(|x| calc(k, i, x).risk))
                    .collect::<Vec<_>>(),
                l: &l
            )
        </div>
        samples(r: &r, code: code)
    })
}
#[component]
async fn schematic(
    cx: &Cx,
    selected: usize,
    reverse: bool,
    gust: f64,
    reason: Reason,
) -> Result<impl View> {
    let zoom = signal(cx, || false);
    let lines = [
        "M306 75 L390 75 Q405 75 419 89 L537 207 Q550 220 550 240 V301 Q550 320 536 334 L438 432 Q425 445 407 445 H370",
        "M306 75 L163 218 Q150 231 150 250 V327 Q150 348 165 363 L232 430 Q247 445 267 445 H370",
        "M306 75 V185 Q306 200 319 213 L357 251 Q370 264 370 280 V445",
    ];
    Ok(view! {
        <figure class=(format!("map r{selected}"))>
            <img alt="" src=(asset!("./assets/terrain.svg"))>
            <figcaption>(t!(map))</figcaption>
            <button
                class="zoom"
                aria-label=(t!(focus))
                @click=$(|_e| zoom.set(!zoom.get()))
            >
                if zoom.get() {
                    "−"
                } else {
                    "+"
                }
            </button>
            <svg
                viewBox=(if zoom.get() { "110 90 490 340" } else { "0 0 700 520" })
                aria-hidden="true"
            >
                for path in lines {
                    <path d=(path)></path>
                }
                <path d=(lines[selected]) class="track"></path>
                for (x, y) in [(306, 75), (370, 445)] {
                    <circle cx=(x) cy=(y) r="10"></circle>
                }
                <text x="306" y="46">
                    (if reverse { "Barcelona" } else { "Terrassa" })
                </text>
                <text x="370" y="490">
                    (if reverse { "Terrassa" } else { "Barcelona" })
                </text>
                <text class="tag" x="107" y="297">"A-2"</text>
                <text class="tag" x="314" y="345">"C-16"</text>
                <text class="tag" x="610" y="261">"C-58"</text>
            </svg>
            if matches!(reason, Reason::Wind | Reason::Rain) {
                <details class="pin">
                    <summary>
                        if reason == Reason::Wind {
                            "≋ "
                            (gust)
                            " km/h"
                        } else {
                            (t!(rain))
                        }
                    </summary>
                    (t!(demo))
                </details>
            }
        </figure>
    })
}

#[component]
async fn controls(
    cx: &Cx,
    car: Signal<bool>,
    rev: Signal<bool>,
    date: Signal<String>,
    hour: Signal<String>,
) -> Result<impl View> {
    let (c, b) = (car.get(), rev.get());
    Ok(view! {
        <div class="bar">
            <h1>
                (if b { "Barcelona" } else { "Terrassa" })
                <button aria-label=(t!(reverse)) @click=$(|_e| rev.set(!rev.get()))>
                    "⇄"
                </button>
                (if b { "Terrassa" } else { "Barcelona" })
            </h1>
            <div class="switch">
                <button
                    aria-pressed=(if !c { "true" } else { "false" })
                    @click=$(|_e| car.set(false))
                >
                    (t!(bike))
                </button>
                <button
                    aria-pressed=(if c { "true" } else { "false" })
                    @click=$(|_e| car.set(true))
                >
                    (t!(car))
                </button>
            </div>
            <select
                aria-label=(t!(day))
                :value=$(date.get())
                @change=$(|e: Event| date.set(e.target.value))
            >
                for i in 0..5 {
                    <option value=(i)>(format!("{:02}/12/26", 16 + i))</option>
                }
            </select>
            <select
                aria-label=(t!(hour))
                :value=$(hour.get())
                @change=$(|e: Event| hour.set(e.target.value))
            >
                for i in 0..23 {
                    <option value=(i)>(format!("{i:02}:00"))</option>
                }
            </select>
            <a href="#plan">
                (t!(plan))
                " ↘"
            </a>
        </div>
    })
}

#[component]
async fn routes(
    cx: &Cx,
    route: Signal<usize>,
    results: &[Report; 3],
    k: usize,
    h: usize,
    code: &'static str,
    l: &Locale,
) -> Result<impl View> {
    let names = NAMES.lines().collect::<Vec<_>>();
    let best = (0..3)
        .filter(|&i| results[i].risk <= Risk::Caution)
        .min_by_key(|&i| (results[i].risk, results[i].gust as u32));
    let r = &results[k];
    Ok(view! {
        <section>
            <div aria-live="polite" class=(format!("hero {:?}", r.risk))>
                <small>
                    (names[k])
                    "  /  "
                    (format!("{h:02}:00 – {:02}:00", h + 2))
                </small>
                <h2>(verdict(r.risk, l))</h2>
                <p>
                    (explanation(r.reason, l))
                    if r.risk != Risk::Go {
                        " · #"
                        (r.point + 1)
                    }
                </p>
            </div>
            <h3>(t!(routes))</h3>
            #[key(i)]
            for i in 0..3 {
                <button
                    class="road"
                    aria-pressed=(if k == i { "true" } else { "false" })
                    @click=$(|_e| route.set(i))
                >
                    <span>
                        <b>(names[i])</b>
                        if best == Some(i) {
                            <em>(t!(best))</em>
                        }
                        if i == 2 {
                            <small>(t!(toll))</small>
                        }
                    </span>
                    <span class=(format!("{:?}", results[i].risk))>
                        (verdict(results[i].risk, l))
                    </span>
                    <small>
                        if results[i].risk == Risk::Unknown {
                            (t!(missing))
                        } else {
                            (decimal(results[i].rain, code))
                            " mm/h  ·  "
                            (results[i].gust)
                            " km/h"
                        }
                    </small>
                </button>
            }
        </section>
    })
}

#[component]
async fn hours(
    cx: &Cx,
    hour: Signal<String>,
    h: usize,
    items: Vec<Report>,
    code: &'static str,
    l: &Locale,
) -> Result<impl View> {
    let start = h.min(17);
    let slot = (start..start + 6)
        .filter(|&x| items[x - start].risk == Risk::Go)
        .min_by_key(|&x| items[x - start].gust as u32);
    Ok(view! {
        <section>
            <h3>(t!(hours))</h3>
            if slot.is_none() {
                <p>(t!(no_hour))</p>
            }
            #[key(x)]
            for x in start..start + 6 {
                let v = &items[x - start];
                let value = x.to_string();
                <button
                    class=(if Some(x) == slot { "row pick" } else { "row" })
                    @click=$(|_e| hour.set(value))
                >
                    <b>(format!("{x:02}:00"))</b>
                    <span>
                        (if Some(x) == slot {
                            t!(suggest).resolve_in(l).to_string()
                        } else {
                            verdict(v.risk, l)
                        })
                    </span>
                    if v.risk != Risk::Unknown {
                        <small>
                            (decimal(v.rain, code))
                            " mm/h · "
                            (v.gust)
                            " km/h"
                        </small>
                    }
                </button>
            }
        </section>
    })
}

#[component]
async fn week(
    cx: &Cx,
    date: Signal<String>,
    threshold: Signal<String>,
    d: usize,
    days: Vec<[Risk; 2]>,
    l: &Locale,
) -> Result<impl View> {
    Ok(view! {
        <section>
            <h3>(t!(week))</h3>
            <div class="days">
                #[key(i)]
                for i in 0..5 {
                    let value = i.to_string();
                    <button
                        aria-pressed=(if i == d { "true" } else { "false" })
                        @click=$(|_e| date.set(value))
                    >
                        <b>
                            (16 + i)
                            "/12"
                        </b>
                        for x in [7, 17] {
                            let risk = days[i][usize::from(x == 17)];
                            <small>
                                (x)
                                ":00"
                            </small>
                            <span class=(format!("{:?}", risk))>
                                (verdict(risk, l))
                            </span>
                        }
                    </button>
                }
            </div>
            <p>(t!(note))</p>
            <label>
                (t!(settings))
                " "
                <select
                    :value=$(threshold.get())
                    @change=$(|e: Event| threshold.set(e.target.value))
                >
                    for x in [25, 30, 35] {
                        <option value=(x)>
                            (x)
                            " km/h"
                        </option>
                    }
                </select>
            </label>
        </section>
    })
}

#[component]
async fn samples(cx: &Cx, r: &Report, code: &'static str) -> Result<impl View> {
    Ok(view! {
        <details>
            <summary>
                (t!(points))
                " · 30"
            </summary>
            <table>
                <thead>
                    <tr>
                        <th>"#"</th>
                        <th>"mm/h"</th>
                        <th>"km/h"</th>
                        <th>"°C"</th>
                    </tr>
                </thead>
                <tbody>
                    for (i, s) in r.samples.iter().enumerate() {
                        <tr>
                            <td>(i + 1)</td>
                            if s.fresh {
                                <td>(decimal(s.rain, code))</td>
                                <td>(s.gust)</td>
                                <td>(s.temp)</td>
                            } else {
                                <td colspan="3">(t!(missing))</td>
                            }
                        </tr>
                    }
                </tbody>
            </table>
        </details>
        <details>
            <summary>(t!(traffic))</summary>
            <p>(t!(offline))</p>
        </details>
        <details>
            <summary>(t!(sources))</summary>
            <p>
                (t!(demo))
                " · 16/12/2026 · Europe/Madrid · "
                (t!(coverage))
                " "
                (r.samples.iter().filter(|s| s.fresh).count())
                "/30"
            </p>
        </details>
    })
}
