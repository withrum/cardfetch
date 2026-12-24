#---1st-stage---#
FROM rust:slim AS builder
WORKDIR /app

ARG TARGETARCH
RUN apt-get update && apt-get install -y --no-install-recommends musl-tools && rm -rf /var/lib/apt/lists/* && \
    case "${TARGETARCH}" in \
        arm64) MUSL_TARGET=aarch64-unknown-linux-musl ;; \
        *)     MUSL_TARGET=x86_64-unknown-linux-musl ;; \
    esac && \
    rustup target add "${MUSL_TARGET}" && \
    echo "${MUSL_TARGET}" > /tmp/musl-target

# Cache dependencies
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && \
    cargo build --release --locked --target "$(cat /tmp/musl-target)" && \
    rm -rf src

# Build static binary
COPY src ./src
RUN touch src/main.rs && \
    cargo build --release --locked --target "$(cat /tmp/musl-target)" && \
    cp "target/$(cat /tmp/musl-target)/release/cardfetch" /usr/local/bin/cardfetch

#---2nd-stage---#
FROM scratch
COPY --from=builder /usr/local/bin/cardfetch /cardfetch
ENTRYPOINT ["/cardfetch"]
