## syntax=docker/dockerfile:1.7

FROM python:3.12-bookworm AS base-system

WORKDIR /workspace

ENV DEBIAN_FRONTEND=noninteractive

# Base tooling: Ruby/Rails, terminal UX, and browser UI stack.
RUN --mount=type=cache,target=/var/cache/apt,sharing=locked \
    --mount=type=cache,target=/var/lib/apt/lists,sharing=locked \
    apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    gnupg \
    git \
    nano \
    vim \
    tmux \
    procps \
    build-essential \
    ruby-full \
    ruby-dev \
    libzmq3-dev \
    libsqlite3-dev \
    xvfb \
    xauth \
    fluxbox \
    x11vnc \
    novnc \
    websockify

# Node.js 20 for Playwright tooling.
RUN --mount=type=cache,target=/var/cache/apt,sharing=locked \
    --mount=type=cache,target=/var/lib/apt/lists,sharing=locked \
    mkdir -p /etc/apt/keyrings \
    && curl -fsSL https://deb.nodesource.com/gpgkey/nodesource-repo.gpg.key \
    | gpg --dearmor -o /etc/apt/keyrings/nodesource.gpg \
    && echo "deb [signed-by=/etc/apt/keyrings/nodesource.gpg] https://deb.nodesource.com/node_20.x nodistro main" \
    > /etc/apt/sources.list.d/nodesource.list \
    && apt-get update \
    && apt-get install -y --no-install-recommends nodejs

FROM base-system AS toolchain

ENV PLAYWRIGHT_BROWSERS_PATH=/ms-playwright

# ffi-rzmq in IRuby expects libzmq.so in common lookup paths.
RUN ln -sf /usr/lib/x86_64-linux-gnu/libzmq.so /usr/lib/libzmq.so

# Install Dagger CLI
RUN curl -s https://dagger.sh/install.sh | sh

# Install Python dependencies
RUN --mount=type=cache,target=/root/.cache/pip,sharing=locked \
    pip install \
    jupyterlab \
    dagger-io

# Install IRuby kernel for Ruby support
RUN --mount=type=cache,target=/root/.local/share/gem,sharing=locked \
    gem install iruby && \
    iruby register

# Rails + Playwright CLI and Chromium browser.
RUN --mount=type=cache,target=/root/.local/share/gem,sharing=locked \
    gem install bundler rails
RUN --mount=type=cache,target=/root/.npm,sharing=locked \
    npm install -g playwright@latest playwright-repl@latest
RUN npx playwright install-deps chromium
RUN playwright install chromium

FROM toolchain AS rails-seed

# Prebuilt lightweight Rails app so localhost:3000 works immediately.
RUN rails new /opt/demo-rails \
    --skip-active-record \
    --skip-javascript \
    --skip-hotwire \
    --skip-action-mailbox \
    --skip-action-text \
    --skip-active-storage \
    --skip-action-cable \
    --skip-test \
    --skip-system-test \
    --skip-bootsnap \
    --skip-bundle \
    && cd /opt/demo-rails \
    && bundle install

FROM toolchain AS lab-runtime

COPY --from=rails-seed /opt/demo-rails /opt/demo-rails

# Re-install gems in the final stage so demo app is runnable.
RUN cd /opt/demo-rails && bundle install

COPY docker/jupyter-dagger/start-lab.sh /usr/local/bin/start-lab.sh
COPY docker/jupyter-dagger/ipython-startup/ /root/.ipython/profile_default/startup/
RUN chmod +x /usr/local/bin/start-lab.sh

# Expose JupyterLab, app, and noVNC ports.
EXPOSE 8888 3000 6080

# Default command: start full lab runtime.
CMD ["/usr/local/bin/start-lab.sh"]
