# Builds rio for Linux on an old system, so it opens on newer ones too.
#   docker build -t rio-linux-build packaging/linux
#   docker run --rm -v "$PWD:/rio" -w /rio rio-linux-build packaging/linux/build.sh
FROM ubuntu:22.04
RUN apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
    curl ca-certificates build-essential perl pkg-config libwebkit2gtk-4.1-dev
RUN curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal
ENV PATH=/root/.cargo/bin:$PATH
