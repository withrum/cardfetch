#---1st-stage---#
FROM rust:slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release 

#---2nd-stage---#
FROM debian:latest
COPY --from=builder /app/target/release/cardfetch /usr/local/bin/cardfetch
CMD ["/usr/local/bin/cardfetch"]
