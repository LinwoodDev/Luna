FROM node:26.15.1-alpine AS node

# Use the latest published Rust image; rustup installs the pinned workspace
# toolchain because the newest compiler may precede its Docker image release.
FROM rust:1.100.1-alpine AS builder
WORKDIR /usr/src/luna
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules/npm /usr/local/lib/node_modules/npm
RUN apk add --no-cache build-base cmake perl pkgconfig openssl-dev openssl-libs-static
COPY rust-toolchain.toml ./
RUN rustup show active-toolchain
COPY cli/package.json cli/pnpm-lock.yaml ./cli/
RUN node /usr/local/lib/node_modules/npm/bin/npm-cli.js install --global \
    "$(node -p "require('./cli/package.json').packageManager")"
WORKDIR /usr/src/luna/cli
ENV CI=true
RUN pnpm install --frozen-lockfile
WORKDIR /usr/src/luna
COPY . .
RUN cargo build --release --locked -p luna_cli
RUN cargo run -p luna_cli --release --locked --example third_party_notices

FROM alpine:latest
RUN apk add --no-cache ca-certificates libgcc
COPY --from=builder /usr/src/luna/target/release/luna_cli /usr/local/bin/luna_cli
COPY --from=builder /usr/src/luna/LICENSE /usr/share/licenses/luna/LICENSE
COPY --from=builder /usr/src/luna/target/THIRD-PARTY-NOTICES.txt /usr/share/licenses/luna/THIRD-PARTY-NOTICES.txt
COPY cli/entrypoint.sh /entrypoint.sh
RUN chmod +x /entrypoint.sh
ENTRYPOINT ["/entrypoint.sh"]
