FROM rust:1.94.1-slim-bookworm AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src src
COPY templates templates
COPY migrations migrations
RUN cargo build --locked --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 10001 --create-home app && mkdir -p /app/var && chown -R app:app /app
WORKDIR /app
COPY --from=build /build/target/release/highinference /usr/local/bin/highinference
COPY static static
COPY data data
USER 10001
ENV DATABASE_URL=sqlite:///app/var/highinference.sqlite BIND=0.0.0.0:3000
VOLUME ["/app/var"]
EXPOSE 3000
ENTRYPOINT ["highinference"]
CMD ["serve"]
