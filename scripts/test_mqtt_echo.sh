#!/bin/sh
set -eu

# Use an isolated CA, broker and password file, even on a venue machine.
tmp=$(mktemp -d)
project="echo-$(basename "$tmp" | tr '[:upper:]' '[:lower:]' | tr -cd 'a-z0-9')"
export MQTT_PASSWORD=probe-only MQTT_VENUE_IP=127.0.0.1
export MQTT_WS_PORT=0
mkdir "$tmp/ca"
cat > "$tmp/test.yaml" <<EOF
services:
  mqtt-certs:
    volumes:
      - "$tmp/ca:/ca"
  mosquitto:
    ports: !override
      - "127.0.0.1:$MQTT_PORT:1883"
      - "127.0.0.1::9001"
      - "127.0.0.1::8883"
EOF
compose() {
    docker compose -p "$project" --env-file .env.example -f compose.yaml -f compose.venue.yaml -f "$tmp/test.yaml" "$@"
}
cleanup() {
    if [ -n "${pid:-}" ]; then kill "$pid" || true; fi
    compose down -v
    rm -rf "$tmp"
}
trap cleanup EXIT
probe() {
    tls=$(compose port mosquitto 8883)
    ws=$(compose port mosquitto 9001)
    "$XTASK" mqtt probe "mqtts://127.0.0.1:${tls##*:}" "ws://127.0.0.1:${ws##*:}/mqtt" --prefix "$project" --ca "$tmp/ca/ca.crt" "$@"
}

cargo build --locked --bin alleycat-rs
compose up -d --wait mosquitto
compose cp mqtt-password:/mosquitto/log/mqtt_backend_password "$tmp/password"
APP_APPLICATION__HOST=127.0.0.1 APP_APPLICATION__PORT="$HTTP_TEST_PORT" \
    APP_MQTT__PASSWORD_FILE="$tmp/password" \
    APP_MQTT__URL="mqtt://127.0.0.1:$MQTT_PORT" target/debug/alleycat-rs &
pid=$!
probe
compose stop mosquitto
# A broker outage must not take down the HTTP transport.
curl --fail --silent --show-error --max-time 5 "http://127.0.0.1:$HTTP_TEST_PORT/health_check"
compose up -d --no-deps --no-recreate --wait mosquitto
probe
kill "$pid"
wait "$pid"
pid=
# Anonymous local tools must not be able to forge retained replies either.
compose exec -T mosquitto mosquitto_pub -V mqttv311 -q 0 -t "test/$project-0/pong" -r -m forged
probe --offline
