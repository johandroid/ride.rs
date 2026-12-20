FROM rust:1.100.1-bookworm AS build
WORKDIR /app
RUN cargo install topcoat-cli --locked --version 0.12.1
COPY Cargo.toml Cargo.lock ./
COPY apps apps
COPY crates crates
COPY config config
RUN cargo build --release --locked && topcoat asset bundle --release --bin tiempo

# Export only these two runtime paths for an SSH installation.
FROM scratch AS runtime-files
COPY --from=build /app/target/release/tiempo /app/tiempo
COPY --from=build /app/target/release/assets/ /app/assets/

# Source distribution only. The runtime below is a single service.
FROM build AS distribution
RUN mkdir -p .cargo && cargo vendor --locked --versioned-dirs vendor > /tmp/vendor.toml \
    && mv /tmp/vendor.toml .cargo/config.toml \
    && tar -czf /tmp/vendor.tar.gz .cargo/config.toml vendor \
    && rm -rf vendor .cargo/config.toml

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends curl ca-certificates && rm -rf /var/lib/apt/lists/* && install -d -o 10001 /data
WORKDIR /app
COPY --from=build /app/target/release/tiempo .
COPY --from=build /app/target/release/assets ./assets
COPY LICENSE LICENSES.md docs/dependencies.tsv /usr/share/doc/tiempo/
COPY apps/web/src/assets/LICENSE.txt /usr/share/doc/tiempo/MapLibre-LICENSE.txt
LABEL org.opencontainers.image.licenses="GPL-3.0-or-later"
ENV HOST=0.0.0.0 PORT=8080 CACHE_PATH=/data/weather.sqlite
USER 10001:10001
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=3s CMD curl -fsS http://127.0.0.1:8080/health/live || exit 1
ENTRYPOINT ["/app/tiempo"]
