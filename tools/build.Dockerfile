# Where tutor and tutor-station are built: the oldest Ubuntu any of the PCs runs. A binary runs on
# its own glibc or a newer one, so one built on a 26.04 PC won't start on a 24.04 one.
FROM ubuntu:24.04
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential pkg-config ca-certificates libgtk-4-dev libxkbcommon-dev libwayland-dev libssl-dev \
    libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev libgstreamer-plugins-bad1.0-dev \
    && rm -rf /var/lib/apt/lists/*
