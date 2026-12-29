FROM rust:slim-trixie AS builder
WORKDIR /usr/src/ame-bot

RUN apt-get update && apt-get install -y --no-install-recommends \
        pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY . .
RUN cargo install --locked --path .

FROM debian:trixie-slim AS final

# runtime libs for the dynamically linked binary
RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates libssl3t64 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /usr/local/cargo/bin/ame-bot /usr/local/bin/ame-bot
CMD ["ame-bot"]
