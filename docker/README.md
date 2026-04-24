# Docker demo environment

This directory contains Docker configurations for the demo environment.

## jupyter-dagger

An all-in-one lab container for running scenario notebooks with real terminal and browser visibility.

### What's inside
- Python 3.12 + JupyterLab
- IRuby kernel
- Ruby + Rails + Bundler
- Node.js + Playwright + Chromium
- Xvfb + fluxbox + x11vnc + noVNC
- tmux + common terminal tools
- Dagger CLI + dagger-io (Python SDK)

### Usage

```bash
# Start the demo environment
make demo-up

# Access JupyterLab at http://localhost:8888
# Access live browser session at http://localhost:6080/vnc.html
# Access demo Rails app at http://localhost:3000

# Stop the demo environment
make demo-down
```

### Notes

- Your workspace is mounted at `/workspace`
- Docker socket is mounted for Dagger to use the host Docker daemon
- Rails app port `3000` is published to host
- Container boots a lightweight demo Rails app from `/opt/demo-rails`
- If `/workspace/url_shortener` exists, startup prefers that app for port `3000`
- No separate venv/toolchain install needed on host
- This image is intentionally heavy: it is a demo/lab image, not a production runtime image

### Build stages

The Dockerfile is split into stages to improve cache reuse during iteration:

- `base-system` - OS packages and Node.js
- `toolchain` - Jupyter/IRuby/Rails/Playwright tooling
- `rails-seed` - prebuilt demo Rails app
- `lab-runtime` - final runnable lab image
