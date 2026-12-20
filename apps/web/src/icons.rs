use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub(crate) async fn glyph(cx: &Cx, kind: &'static str) -> Result<impl View> {
    let path = match kind {
        "sun" => {
            "M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0 M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1M5 19l1-1M18 6l1-1"
        }
        "moon" => "M21 13A9 9 0 1 1 11 3a8 8 0 0 0 10 10Z",
        "cloud" => "M6 19a5 5 0 0 1-1-10 7 7 0 0 1 13 1 4.5 4.5 0 1 1 0 9Z",
        "calendar" => "M4 5h16v16H4z M8 3v4m8-4v4M4 10h16",
        "camera" => "M3 7h4l2-3h6l2 3h4v13H3z M16 13a4 4 0 1 1-8 0 4 4 0 1 1 8 0",
        "works" => "M3 7h18v7H3z M4 14v6 M20 14v6 M4 13l4-6 M10 13l4-6 M16 13l4-6",
        "queue" => "M3 17v-6l3-6h12l3 6v6z M3 11h18 M6 14h2 M16 14h2 M5 17v3 M19 17v3",
        "closed" => "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0 M6 12h12",
        "accident" => "M12 2l2 6 6-4-2 7 4 3-7 1-3 7-3-7-7-1 4-3-2-7 6 4z",
        "rain" => {
            "M5 14a4 4 0 0 1 1-8 6 6 0 0 1 11 2 3 3 0 0 1 1 6 M8 16l-2 4 M13 16l-2 4 M18 16l-2 4"
        }
        "wind" => "M2 8h10a3 3 0 1 0-3-3 M2 12h17a2.5 2.5 0 1 0-2.5-2.5 M4 16h10a3 3 0 1 1-3 3",
        "storm" => "M14 2L4 14h7l-1 8 10-13h-7z",
        "cold" => "M9 14V5a3 3 0 0 1 6 0v9a5 5 0 1 1-6 0 M12 9v9 M18 6h3 M18 10h2",
        "snow" => {
            "M12 2v20 M3 7l18 10 M3 17L21 7 M9 4l3 3 3-3 M9 20l3-3 3 3 M4 11l4-1-1-4 M20 13l-4 1 1 4"
        }
        "fog" => "M4 5h16 M2 10h11 M17 10h5 M3 15h18 M5 20h14",
        _ => "M12 2L1 21h22z M12 9v5 M12 17v.4",
    };
    Ok(view! {
        <svg
            width="20"
            height="20"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            <path d=(path)></path>
        </svg>
    })
}
