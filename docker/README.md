# Docker demo environment

This directory contains Docker configurations for the demo environment.

## jupyter-dagger

A JupyterLab + Dagger container for running scenario notebooks with full interactivity.

### What's inside
- Python 3.12
- JupyterLab
- Dagger CLI
- dagger-io (Python SDK)

### Usage

```bash
# Start the demo environment
make demo-up

# Access JupyterLab at http://localhost:8888

# Stop the demo environment
make demo-down
```

### Notes

- Your workspace is mounted at `/workspace`
- Docker socket is mounted for Dagger to use the host Docker daemon
- No need for separate venv — everything is baked into the container
