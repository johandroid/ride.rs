use crate::schedule::Reading;
use topcoat::{
    Result,
    asset::asset,
    context::Cx,
    view::{View, component, view},
};

use crate::t;
use topcoat::l10n::Locale;
pub fn symbol(w: &Reading, h: usize) -> &'static str {
    match w.code {
        95..=99 => "storm",
        71..=77 | 85 | 86 => "snow",
        45 | 48 => "fog",
        56 | 57 | 66 | 67 => "snow",
        _ if w.mm > 0. => "rain",
        _ if w.gust >= 35. => "wind",
        2 | 3 => "cloud",
        _ if night(w.start, h) => "moon",
        _ => "sun",
    }
}
pub fn condition(w: &Reading, h: usize, l: &Locale) -> String {
    let description = match symbol(w, h) {
        "storm" => t!(wx_thunder).resolve_in(l),
        "snow" if matches!(w.code, 56 | 57 | 66 | 67) => t!(freeze).resolve_in(l),
        "snow" => t!(wx_snow).resolve_in(l),
        "fog" => t!(wx_fog).resolve_in(l),
        "rain" => t!(wx_rain).resolve_in(l),
        "wind" => t!(wx_wind).resolve_in(l),
        "cloud" => t!(wx_cloud).resolve_in(l),
        "moon" => t!(wx_night).resolve_in(l),
        _ => t!(wx_sun).resolve_in(l),
    };
    if !night(w.start, h) {
        return description.to_string();
    }
    let cycle = lunation(w.start);
    let phase = match (cycle * 8.).round().rem_euclid(8.) as usize {
        0 => t!(new_moon).resolve_in(l),
        1 => t!(waxing).resolve_in(l),
        2 => t!(first_quarter).resolve_in(l),
        3 => t!(waxing_gibbous).resolve_in(l),
        4 => t!(full_moon).resolve_in(l),
        5 => t!(waning_gibbous).resolve_in(l),
        6 => t!(last_quarter).resolve_in(l),
        _ => t!(waning).resolve_in(l),
    };
    format!("{description} · {phase}")
}
// Mean lunar cycle since 2000-01-06 18:14 UTC. Both the label and the
// illuminated part use this approximation, independent of the travel advice.
fn lunation(t: i64) -> f64 {
    ((t as f64 - 947_182_440.) / (86_400. * 29.530589)).rem_euclid(1.)
}

fn moonlight(t: i64) -> String {
    let fraction = lunation(t);
    let shadow = (fraction * std::f64::consts::TAU).cos();
    let limb = u8::from(fraction < 0.5);
    let sweep = if shadow < 0. { limb } else { 1 - limb };
    let radius = 22. * shadow.abs();
    format!("M24 2 A22 22 0 0 {limb} 24 46 A{radius:.3} 22 0 0 {sweep} 24 2Z")
}

// Approximate daylight at the corridor's latitude. Used only for scenery.
fn night(t: i64, h: usize) -> bool {
    let z = jiff::Timestamp::from_second(t)
        .unwrap()
        .in_tz("Europe/Madrid")
        .unwrap();
    let season = ((f64::from(z.day_of_year()) - 172.) * std::f64::consts::TAU / 365.25).cos();
    let midday = 12. - 2.1 / 15. + f64::from(z.offset().seconds()) / 3600.;
    (h as f64 - midday).abs() > 6. + 1.53 * season
}
#[component]
pub async fn scenery(cx: &Cx, reading: Option<&Reading>, hour: usize) -> Result<impl View> {
    let kind = reading.map_or("unknown", |w| symbol(w, hour));
    let dark = reading.is_some_and(|w| night(w.start, hour));
    let wet = matches!(kind, "rain" | "storm");
    let gust = reading.map_or(0., |w| w.gust);
    let strength = if gust >= 55. {
        "gale severe"
    } else if gust >= 35. {
        "gale"
    } else if gust > 5. {
        "breeze"
    } else {
        "still"
    };
    let photo = if wet {
        asset!("./assets/rain.webp")
    } else if dark {
        asset!("./assets/night.webp")
    } else if matches!(kind, "sun" | "wind") {
        asset!("./assets/sun.webp")
    } else {
        asset!("./assets/cloud.webp")
    };
    Ok(view! {
        <div
            class=(format!("scenery {kind} {strength}"))
            style=(format!(
                "--pace:{:.2}s;--flex:{:.2}deg;--bend:{:.2}deg",
                (6. - gust / 12.).clamp(1.5, 5.),
                (gust / 6.).min(14.),
                (gust / 5.).min(17.),
            ))
            aria-hidden="true"
        >
            <img class="horizon" alt="" src=(photo)>
            if let Some(w) = reading.filter(|_| dark && !wet && kind != "snow") {
                <svg class="lunar" viewBox="0 0 48 48">
                    <circle cx="24" cy="24" r="22" fill="#263e61" opacity=".65" />
                    <path d=(moonlight(w.start)) fill="#fff9dc" />
                    <g fill="#8d969e" opacity=".14">
                        <circle cx="31" cy="16" r="5" />
                        <circle cx="20" cy="12" r="3" />
                        <circle cx="15" cy="25" r="7" />
                        <circle cx="34" cy="35" r="3" />
                    </g>
                </svg>
            }
            if wet || kind == "snow" {
                <div class="shower">
                    for i in 0..110 {
                        <span
                            style=(format!(
                                "left:{}%;animation-delay:-{}ms;animation-duration:{}ms;",
                                (i * 41) % 125,
                                (i * 317) % 2500,
                                if kind == "snow" {
                                    2600 + i * 13
                                } else {
                                    520 + i % 6 * 70
                                },
                            ))
                        ></span>
                    }
                </div>
            }
            if kind == "storm" {
                <div class="flash"></div>
            }
            if gust > 5. {
                <div class="verge">
                    for i in 0..4 {
                        <svg viewBox="0 0 220 140" style=(format!("--i:{i}"))>
                            <g fill="currentColor">
                                for j in 0..64 {
                                    let x = (j * 31 + i * 17) % 209 + 10;
                                    let y = (j * 71 + i * 23) % 74 + 26 + x / 6;
                                    let lean = (j * 43 + i * 13) % 70 - 46;
                                    let tip = lean * 2 / 3 - 14;
                                    <path
                                        d=(format!(
                                            "M{x} 144 q{} {} {tip} -{y} Q{} {} {} 144Z",
                                            lean / 5,
                                            -y * 4 / 5,
                                            x + lean / 4,
                                            144 - y * 3 / 4,
                                            x + 3,
                                        ))
                                    />
                                    if j % 6 == 0 {
                                        <path
                                            d=(format!(
                                                "M{} {} q-4 -14 -18 -21 q5 15 18 21",
                                                x + tip,
                                                144 - y,
                                            ))
                                            fill="#d6b571"
                                        />
                                    }
                                }
                            </g>
                        </svg>
                    }
                </div>
            }
            if gust >= 35. {
                pine()
            }
        </div>
    })
}

// A pine in three moving layers. Branches rotate at their forks while the crown
// follows the flexible tip of the trunk. Shared sprays keep the SVG small.
#[component]
async fn pine(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <svg class="pine" viewBox="0 0 320 300" fill="none">
            <defs>
                <g id="needles">
                    <path
                        fill="#102f31"
                        d="M-78 3l18-6 -9-2 17-4 -5-3 15 1 -2-5 17 2 4-6 10 5 4-3 13 6 7-2 17 5 -4 3 19 6 -12 3 5 3 -20 1 -2 5 -18-3 -8 3 -11-5 -9 5 -7-3 -15 5 3-4 -19 3 4-5 -17 1 4-4z"
                    />
                    for j in 0..54 {
                        let x = (j * 41) % 118 - 68;
                        let y = (j * 29) % 24 - 13 + (x + 9) * (x + 9) / 570;
                        <path
                            d=(format!(
                                "M{x} {y} l-13 -2 7 -2 -5 -3 13 1 -3 -5 9 4 4 -1 4 5 -7 2 -6 -1z",
                            ))
                            fill=([
                                "#112c30",
                                "#193c37",
                                "#194337",
                                "#2d5542",
                                "#3e6646",
                                "#5b784a",
                            ][(j % 4 + if y < -4 { 2 } else { 0 }) as usize])
                        />
                    }
                </g>
                <g id="spray">
                    <path
                        d="M2 1Q-9 -19 -38 -28L-58 -40L-36 -30L-52 -52L-30 -30L-9 -19L-16 -46L-5 -20L10 -39L4 -16L33 -32Q11 -15 2 1Z"
                        fill="#192d2e"
                    />
                    <use
                        href="#needles"
                        transform="translate(-49 -39) scale(.76 .85)"
                    />
                    <use href="#needles" transform="translate(22 -35) scale(.61 .85)" />
                    <use href="#needles" transform="translate(-8 -48) scale(.82 .95)" />
                    <use
                        href="#needles"
                        transform="translate(-28 -31) scale(.55 .62)"
                        opacity=".8"
                    />
                </g>
            </defs>
            <g class="timber">
                <path
                    d="M257 300 C251 263 247 218 221 183 Q209 165 186 147 L183 117 L193 147 L224 173 Q209 122 163 75 L139 41 L171 73 Q189 96 200 102 L217 65 L206 107 Q229 139 236 183 C260 220 267 267 278 300Z"
                    fill="#10232a"
                />
                <path
                    d="M268 294Q251 205 232 184 Q216 116 171 78 Q219 122 236 178 Q260 213 268 294Z"
                    fill="#916c4c"
                />
                <path
                    d="M224 190Q180 156 134 153L94 125L139 148L171 153L137 123L186 154L211 166Z M228 161Q248 135 251 98L255 125L284 104L255 134L231 174Z M195 110Q159 90 101 98L83 82L106 92L146 89L115 65L154 88L193 102Z"
                    fill="#132730"
                />
                for (i, (x, y, angle, size)) in [
                    (235, 155, 13, 0.78),
                    (253, 130, 21, 0.61),
                    (136, 152, -4, 0.81),
                    (186, 159, -3, 0.56),
                    (106, 96, -5, 0.73),
                    (168, 92, 0, 1.04),
                    (208, 110, 9, 0.87),
                    (154, 65, -3, 0.84),
                ].into_iter().enumerate() {
                    <g
                        transform=(format!(
                            "translate({x} {y}) rotate({angle}) scale({size})",
                        ))
                    >
                        <g
                            class="limb"
                            style=(format!("animation-delay:-{}ms", i * 173))
                        >
                            <use href="#spray" />
                        </g>
                    </g>
                }
            </g>
            <path
                fill="#11242b"
                d="M184 300L193 295L201 298L218 290L232 293L246 287L258 288L281 285L300 298L313 300Z"
            />
            for i in 0..7 {
                <path
                    class="drift"
                    d="M0 0q-6 -5 -13 1Q-6 4 0 0"
                    fill="#a9be70"
                    style=(format!(
                        "--y:{}px;animation-delay:-{}ms",
                        60 + i * 13,
                        i * 817,
                    ))
                />
            }
        </svg>
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lunar_phase_tracks_both_halves_of_the_cycle() {
        // Synthetic exact quarters of the mean cycle.
        let quarter = |i| 947_182_440_i64 + i * 637_861_i64;
        for i in 0_i64..4 {
            assert!((lunation(quarter(i)) - i as f64 * 0.25).abs() < 0.00001);
        }
        assert!(moonlight(quarter(1)).starts_with("M24 2 A22 22 0 0 1"));
        assert!(moonlight(quarter(3)).starts_with("M24 2 A22 22 0 0 0"));
    }
}
