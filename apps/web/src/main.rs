#![recursion_limit = "256"]
#![forbid(unsafe_code)]
mod departure;
mod fixture;
mod nature;
mod overlay;
mod ride;
mod roads;
mod routing;
mod schedule;
mod traffic;
mod weather;
use topcoat::{
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{RouterBuilderDiscoverExt, module_router},
    runtime::RuntimeLayer,
};
topcoat::l10n::fluent::messages!("./l10n/{locale}.ftl");
mod _home;
mod corridor;
mod http;
mod icons;
mod outlook;
mod planner;
mod presentation;
mod simulation;
#[tokio::main]
async fn main() -> std::io::Result<()> {
    let demo = match std::env::var("MODE").as_deref() {
        Ok("fixture") | Err(std::env::VarError::NotPresent) => true,
        Ok("regional") => false,
        _ => panic!("invalid MODE"),
    };
    let app = module_router!()
        .with(topcoat::router::BodyLimit::max(16384))
        .with(demo)
        .with(weather::start(demo))
        .with(traffic::Corridor::start(demo))
        .with(routing::Router::new())
        .discover()
        .assets(AssetBundle::load()?)
        .layer(RuntimeLayer::new())
        .build();
    let host = std::env::var("HOST").unwrap_or("127.0.0.1".into());
    let port = std::env::var("PORT")
        .unwrap_or("8080".into())
        .parse::<u16>()
        .expect("PORT");
    topcoat::serve(tokio::net::TcpListener::bind((host, port)).await?, app).await
}

use topcoat::router::{Body, Next, layer, response::Response};
use topcoat::{Result, context::Cx};
#[layer]
async fn headers(cx: &Cx, body: Body, next: Next<'_>) -> Result<Response> {
    let mut res = next.run(cx, body).await?;
    let h = res.headers_mut();
    h.insert("referrer-policy", "no-referrer".parse().unwrap());
    h.insert("x-content-type-options", "nosniff".parse().unwrap());
    h.entry("cache-control")
        .or_insert("no-store".parse().unwrap());
    h.insert("content-security-policy","default-src 'self'; script-src 'self' 'unsafe-eval'; base-uri 'none'; frame-ancestors 'none'; object-src 'none'; worker-src 'self' blob:; img-src 'self' data: blob:; style-src 'self' 'unsafe-inline'; form-action 'self'".parse().unwrap());
    Ok(res)
}
