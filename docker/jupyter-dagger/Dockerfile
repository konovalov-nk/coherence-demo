FROM python:3.12-slim

WORKDIR /workspace

# Install system dependencies
RUN apt-get update && apt-get install -y \
    curl \
    ruby \
    ruby-dev \
    libzmq3-dev \
    build-essential \
    && rm -rf /var/lib/apt/lists/*

# ffi-rzmq in IRuby expects libzmq.so in common lookup paths.
RUN ln -sf /usr/lib/x86_64-linux-gnu/libzmq.so /usr/lib/libzmq.so

# Install Dagger CLI
RUN curl -s https://dagger.sh/install.sh | sh

# Install Python dependencies
RUN pip install --no-cache-dir \
    jupyterlab \
    dagger-io

# Install IRuby kernel for Ruby support
RUN gem install iruby && \
    iruby register

# Expose JupyterLab port
EXPOSE 8888

# Default command: start JupyterLab
CMD ["jupyter", "lab", "--ip=0.0.0.0", "--port=8888", "--no-browser", "--allow-root", "--NotebookApp.token=''"]
