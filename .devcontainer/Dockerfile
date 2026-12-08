FROM node:24-bookworm-slim AS node

FROM rust:1.99-bookworm
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s /usr/local/lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s /usr/local/lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx \
    && rustup component add rustfmt clippy

ARG UID=1000
ARG GID=1000
RUN groupadd --gid "$GID" dev \
    && useradd --uid "$UID" --gid "$GID" --create-home --shell /bin/bash dev \
    && mkdir -p /workspace/node_modules /workspace/target \
    && chown -R dev:dev /workspace /usr/local/cargo

USER dev
WORKDIR /workspace
