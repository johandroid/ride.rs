use topcoat::{
    Result,
    context::{Cx, context},
    router::route,
};
#[route(GET "/health/live")]
async fn health(cx: &Cx) -> Result<&'static str> {
    Ok("ok")
}
#[route(GET "/health/ready")]
async fn ready(cx: &Cx) -> Result<&'static str> {
    Ok(if *context::<bool>(cx) {
        "fixture"
    } else {
        "regional"
    })
}

use topcoat::router::{Body, response::Response};
fn static_response(kind: &str, bytes: &'static [u8]) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", kind)
        .body(Body::from(bytes))?)
}
#[route(GET "/app.webmanifest")]
async fn manifest(cx: &Cx) -> Result<Response> {
    static_response(
        "application/manifest+json",
        include_bytes!("assets/app.webmanifest"),
    )
}
#[route(GET "/sw.js")]
async fn worker(cx: &Cx) -> Result<Response> {
    static_response("text/javascript", include_bytes!("assets/sw.js"))
}
#[route(GET "/small.png")]
async fn small(cx: &Cx) -> Result<Response> {
    static_response("image/png", include_bytes!("assets/small.png"))
}
#[route(GET "/large.png")]
async fn large(cx: &Cx) -> Result<Response> {
    static_response("image/png", include_bytes!("assets/large.png"))
}
#[route(GET "/valles.geojson")]
async fn basemap(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "application/geo+json")
        .header("Content-Encoding", "gzip")
        .header("Cache-Control", "public, max-age=86400")
        .body(Body::from(&include_bytes!("assets/valles.json.gz")[..]))?)
}

#[route(GET "/roads.bin")]
async fn regional_roads(cx: &Cx) -> Result<Response> {
    static_response("application/octet-stream", include_bytes!("../roads.bin"))
}
