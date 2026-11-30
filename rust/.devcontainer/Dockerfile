# syntax=docker/dockerfile:1

ARG IMAGE_VARIANT=trixie
ARG RUST_VERSION=1.100


FROM rust:${RUST_VERSION}-${IMAGE_VARIANT} AS rust_img
ARG DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install --no-install-recommends -y \
    clang && \
    rm -rf /var/lib/apt/lists/*
ARG REPO=/ws
RUN set -x; \
    echo "#!/bin/sh" > /usr/local/bin/aoc; \
    echo "cd $REPO/rust && cargo run --release --quiet -- \$@" >> /usr/local/bin/aoc; \
    chmod +x /usr/local/bin/aoc
ARG USERNAME=dev
RUN useradd --create-home --user-group --no-log-init "$USERNAME"
WORKDIR /home/${USERNAME}
USER ${USERNAME}
COPY rust-toolchain.toml ./
RUN rustup toolchain install
CMD ["sleep", "infinity"]
