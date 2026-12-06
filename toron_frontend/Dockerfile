# ==============================================================================
# Build stage: Dioxus Web (WASM) compiler
# ==============================================================================
FROM rust:1-slim-bookworm AS builder

WORKDIR /app

# Install system dependencies & curl
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    curl \
    binaryen \
    nodejs \
    npm \
    && rm -rf /var/lib/apt/lists/*

# Add WebAssembly target
RUN rustup target add wasm32-unknown-unknown

# Install dioxus-cli with a pinned cargo-binstall release binary
ARG CARGO_BINSTALL_VERSION=1.29.0
ARG DIOXUS_CLI_VERSION=0.7.10
RUN curl -fsSL --proto '=https' --tlsv1.2 \
      "https://github.com/cargo-bins/cargo-binstall/releases/download/v${CARGO_BINSTALL_VERSION}/cargo-binstall-$(uname -m)-unknown-linux-musl.tgz" \
    | tar -xz -C /usr/local/cargo/bin \
    && cargo binstall --no-confirm "dioxus-cli@${DIOXUS_CLI_VERSION}"

# Bundle the PowerSync web SDK and its worker into assets/powersync (see doc/adr/0002)
COPY powersync_bridge/package.json powersync_bridge/package-lock.json ./powersync_bridge/
RUN cd powersync_bridge && npm ci
COPY powersync_bridge/build.mjs ./powersync_bridge/build.mjs
COPY powersync_bridge/src ./powersync_bridge/src
RUN cd powersync_bridge && npm run build

# Copy manifests and configs
COPY Cargo.toml Cargo.lock ./
COPY Dioxus.toml ./

# Copy source code and optional assets
COPY src ./src
COPY assets* ./assets/

# Build the Dioxus web bundle; fail the image build if it does not compile
RUN dx build --release --platform web \
    && mkdir -p /app/dist-final \
    && cp -r /app/target/dx/toron_frontend/release/web/public/. /app/dist-final/

# ==============================================================================
# Runtime stage: High-performance Nginx static server & reverse proxy
# ==============================================================================
FROM nginx:alpine AS runner

COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=builder /app/dist-final /usr/share/nginx/html

EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
