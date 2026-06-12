####
# Multi-stage Dockerfile for the Chronos Rust microservices workspace.
#
# Build (from the rust-services/ directory) for one of:
#   chronos-appointments, ical-agenda, push-sender, push-subscriptions
#
#   docker build --build-arg SERVICE=ical-agenda -t chronos/ical-agenda .
#
# Run:
#   docker run -i --rm -p 8080:8080 \
#     -e PORT=8080 -e DATABASE_URL=postgres://... \
#     chronos/ical-agenda
#
# chronos-auth is a library crate only and is not buildable as a service.
###

# ---- Planner: compute a build recipe so dependency layers can be cached ----
FROM rust:1-bookworm AS chef
RUN cargo install cargo-chef --locked
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ---- Builder: cook cached dependencies, then build the selected binary ----
FROM chef AS builder
ARG SERVICE
RUN test -n "$SERVICE" || (echo "ERROR: --build-arg SERVICE=<service-name> is required" >&2 && exit 1)

COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

COPY . .
RUN cargo build --release --package "${SERVICE}" \
    && cp "target/release/${SERVICE}" /app/service

# ---- Runtime: minimal Debian image with a non-root user ----
FROM debian:bookworm-slim AS runtime
ARG SERVICE
ENV SERVICE_BIN=${SERVICE}

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --shell /usr/sbin/nologin chronos

WORKDIR /app
COPY --from=builder --chown=chronos:chronos /app/service /app/service

USER chronos
EXPOSE 8080

ENTRYPOINT ["/app/service"]
