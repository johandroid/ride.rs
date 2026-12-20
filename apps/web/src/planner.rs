use crate::t;
use crate::{
    presentation::{decimal, language},
    routing,
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use topcoat::{
    context::context,
    runtime::{Event, shard, signal},
};
#[component]
pub(crate) async fn planner(cx: &Cx, lang: String) -> Result<impl View> {
    let from = signal(cx, String::new);
    let to = signal(cx, String::new);
    let origin = signal(cx, String::new);
    let destination = signal(cx, String::new);
    let mode = signal(cx, || false);
    let tolls = signal(cx, || false);
    let auto = signal(cx, || false);
    let avoid = signal(cx, || false);
    Ok(view! {
        <details id="plan" open=(true)>
            <summary>(t!(custom))</summary>
            <div class="bar">
                <label>
                    (t!(from))
                    <input
                        maxlength="160"
                        :value=$(from.get())
                        @input=$(|e: Event| from.set(e.target.value))
                    >
                </label>
                <button
                    aria-label=(t!(reverse))
                    @click=$(|_e| {
                        let a = from.get();
                        from.set(to.get());
                        to.set(a);
                    })
                >
                    "⇄"
                </button>
                <label>
                    (t!(to))
                    <input
                        maxlength="160"
                        :value=$(to.get())
                        @input=$(|e: Event| to.set(e.target.value))
                    >
                </label>
                <button
                    aria-pressed=(if mode.get() { "true" } else { "false" })
                    @click=$(|_e| mode.set(!mode.get()))
                >
                    if mode.get() {
                        (t!(car))
                    } else {
                        (t!(bike))
                    }
                </button>
                <button
                    aria-pressed=(if tolls.get() { "true" } else { "false" })
                    @click=$(|_e| tolls.set(!tolls.get()))
                >
                    (t!(avoid_toll))
                </button>
                <button
                    class="pick"
                    @click=$(|_e| {
                        origin.set(from.get());
                        destination.set(to.get());
                        auto.set(mode.get());
                        avoid.set(tolls.get());
                    })
                >
                    (t!(search))
                </button>
            </div>
            journey(
                lang: lang,
                from: $(origin.get()),
                to: $(destination.get()),
                car: $(auto.get()),
                avoid: $(avoid.get())
            )
        </details>
    })
}
#[shard]
async fn journey(
    cx: &Cx,
    lang: String,
    from: String,
    to: String,
    car: bool,
    avoid: bool,
) -> Result<impl View> {
    let (code, l) = language(&lang);
    let cx = cx.with(l);
    let requested = !from.is_empty() || !to.is_empty();
    let routes = if requested {
        context::<routing::Router>(&cx)
            .plan(&from, &to, car, avoid)
            .await
    } else {
        vec![]
    };
    let lines =
        serde_json::to_string(&routes.iter().map(|r| r.line()).collect::<Vec<_>>()).unwrap();
    Ok(view! {
        if requested {
            if routes.is_empty() {
                <p role="status">(t!(unavailable))</p>
            } else {
                <h3>
                    (from)
                    " → "
                    (to)
                    " · "
                    if car {
                        (t!(car))
                    } else {
                        (t!(bike))
                    }
                </h3>
                <p>
                    (t!(unknown))
                    " · "
                    (t!(no_traffic))
                </p>
                <div class="geo" data-lines=(lines)></div>
                <small>
                    "© OpenStreetMap contributors · Photon / Valhalla · "
                    (t!(free))
                </small>
                for (i, r) in routes.iter().enumerate() {
                    <button class="choice" data-index=(i)>
                        "#"
                        (i + 1)
                        " · "
                        (decimal(r.distance / 1000., code))
                        " km · "
                        ((r.duration / 60.).ceil() as usize)
                        " min"
                    </button>
                }
            }
        }
    })
}
