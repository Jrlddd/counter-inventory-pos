#!/usr/bin/env bash
set -euo pipefail

export APP_URL="${APP_URL:-${RENDER_EXTERNAL_URL:?Missing public URL}}"
export APP_KEY="${APP_KEY:-base64:${APP_KEY_BASE64:?Missing application key}}"
export SERVER_HOST=0.0.0.0
export SERVER_PORT="${PORT:-8000}"
: "${RESEND_API_KEY:?Missing Resend API key}" "${MAIL_FROM_ADDRESS:?Missing sender address}"

my-rust-app shop:check-launch
my-rust-app migrate --force
my-rust-app queue:work &
worker=$!
my-rust-app &
server=$!

stop() {
    kill -TERM "$server" "$worker" 2>/dev/null || true
    wait "$server" "$worker" 2>/dev/null || true
}
trap stop EXIT
trap 'exit 0' TERM INT
wait -n "$server" "$worker"
exit 1
