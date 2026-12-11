FROM debian:trixie-slim

ARG USER_UID=1000
ARG USER_GID=1000

# Build tools and the UI framework's X11 libraries, Mesa's software Vulkan driver, and the virtual display with its viewer.
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential ca-certificates curl git pkg-config python3 \
        libxkbcommon-dev libxkbcommon-x11-0 libvulkan1 mesa-vulkan-drivers libfontconfig1 \
        xvfb x11-utils x11vnc openbox novnc websockify \
    && rm -rf /var/lib/apt/lists/*

RUN groupadd --non-unique --gid "${USER_GID}" antheos \
    && useradd --non-unique --uid "${USER_UID}" --gid antheos --create-home --shell /bin/bash antheos

COPY entrypoint.sh /usr/local/bin/antheos-desktop-entrypoint
COPY openbox.xml /etc/antheos-desktop/openbox.xml
RUN chmod 0755 /usr/local/bin/antheos-desktop-entrypoint

USER antheos
WORKDIR /workspace
ENV HOME=/home/antheos \
    PATH=/home/antheos/.cargo/bin:${PATH} \
    CARGO_TARGET_DIR=/home/antheos/target

# Create the build directory as this user, so a new named volume inherits its ownership.
RUN mkdir -p /home/antheos/target

# The repository's rust-toolchain.toml tracks stable, so the image ships the same toolchain.
RUN curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable \
        --component rustfmt --component clippy

ENTRYPOINT ["/usr/local/bin/antheos-desktop-entrypoint"]
CMD ["./antheos", "run", "--ui"]
