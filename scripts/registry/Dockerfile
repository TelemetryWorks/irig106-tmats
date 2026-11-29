# PDF A: CI-only maintenance tool, never a project/build dependency.
FROM debian:bookworm-slim@sha256:311f7a192fd9a92b165a86b32fa3aae9005b11849bfb1db2d4fd784559ee464f
RUN rm -f /etc/apt/sources.list.d/debian.sources \
    && printf '%s\n' \
      'deb [check-valid-until=no] http://snapshot.debian.org/archive/debian/20261101T000000Z bookworm main' \
      'deb [check-valid-until=no] http://snapshot.debian.org/archive/debian-security/20261101T000000Z bookworm-security main' \
      > /etc/apt/sources.list \
    && apt-get -o Acquire::Retries=3 update \
    && apt-get install --no-install-recommends -y poppler-utils=22.12.0-2+deb12u3 \
    && rm -rf /var/lib/apt/lists/*
COPY tool.sh /tool.sh
ENTRYPOINT ["/bin/sh", "/tool.sh"]
