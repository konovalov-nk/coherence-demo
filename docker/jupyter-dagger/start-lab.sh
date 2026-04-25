#!/usr/bin/env bash

set -euo pipefail

: "${DISPLAY:=:99}"
: "${JUPYTER_PORT:=8888}"
: "${NOVNC_PORT:=6080}"
: "${JUPYTER_TOKEN:=}"
: "${WORKSPACE_DIR:=/workspace}"
: "${RAILS_PORT:=3000}"

mkdir -p /tmp/lab-logs

display_num="${DISPLAY#:}"
rm -f "/tmp/.X${display_num}-lock" "/tmp/.X11-unix/X${display_num}"

Xvfb "${DISPLAY}" -screen 0 1440x1000x24 >/tmp/lab-logs/xvfb.log 2>&1 &
for _ in $(seq 1 50); do
  [ -S "/tmp/.X11-unix/X${display_num}" ] && break
  sleep 0.1
done

DISPLAY="${DISPLAY}" fluxbox >/tmp/lab-logs/fluxbox.log 2>&1 &
x11vnc -display "${DISPLAY}" -forever -shared -nopw -listen 0.0.0.0 >/tmp/lab-logs/x11vnc.log 2>&1 &

if [ -x /usr/share/novnc/utils/novnc_proxy ]; then
  /usr/share/novnc/utils/novnc_proxy --listen "${NOVNC_PORT}" --vnc localhost:5900 \
    >/tmp/lab-logs/novnc.log 2>&1 &
else
  websockify --web=/usr/share/novnc "${NOVNC_PORT}" localhost:5900 \
    >/tmp/lab-logs/novnc.log 2>&1 &
fi

RAILS_APP_DIR="/opt/demo-rails"
if [ -x "${WORKSPACE_DIR}/url_shortener/bin/rails" ]; then
  RAILS_APP_DIR="${WORKSPACE_DIR}/url_shortener"
fi

if [ -x "${RAILS_APP_DIR}/bin/rails" ]; then
  (
    cd "${RAILS_APP_DIR}"
    bundle check >/dev/null 2>&1 || bundle install
    bundle exec rails server -b 0.0.0.0 -p "${RAILS_PORT}" >/tmp/lab-logs/rails.log 2>&1
  ) &
fi

echo "Lab runtime is starting..."
echo "  - JupyterLab: http://localhost:${JUPYTER_PORT}"
echo "  - noVNC browser: http://localhost:${NOVNC_PORT}/vnc.html"
echo "  - Rails app: http://localhost:${RAILS_PORT}"
echo "  - Rails app dir: ${RAILS_APP_DIR}"
echo "  - Workspace: ${WORKSPACE_DIR}"

exec jupyter lab \
  --ip=0.0.0.0 \
  --port="${JUPYTER_PORT}" \
  --no-browser \
  --allow-root \
  --ServerApp.root_dir="${WORKSPACE_DIR}" \
  --IdentityProvider.token="${JUPYTER_TOKEN}" \
  --ServerApp.token="${JUPYTER_TOKEN}" \
  --ServerApp.terminado_settings='{"shell_command":["/bin/bash","-lc","cd /workspace && exec /bin/bash"]}'
