#!/bin/sh
set -eu

# Exercise the real broker with disposable credentials, ports and storage.
test_env=$(mktemp)
project="alleycat-mqtt-test-$(basename "$test_env" | tr '[:upper:]' '[:lower:]' | tr -cd 'a-z0-9')"
unset MQTT_PASSWORD
export MQTT_PORT=0 MQTT_WS_PORT=0
compose() {
    docker compose -p "$project" -f compose.yaml --env-file .env.example --env-file "$test_env" "$@"
}
cleanup() {
    compose down -v
    rm -f "$test_env"
}
trap cleanup EXIT

deploy() {
    printf "MQTT_PASSWORD='%s'\n" "$1" > "$test_env"
    compose up -d --wait mosquitto
    compose exec -T mosquitto sh -ec 'kill -HUP 1'
}
publish() {
    compose exec -T mosquitto timeout 5 mosquitto_pub --ws -p 9001 -u alleycat -P "$1" -t test/login/ping -m hello
}

first='test $password #1'
deploy "$first"
credential() {
    compose run --rm --no-deps -T --entrypoint sh mqtt-password -ec '
        file=/mosquitto/log/mqtt_backend_password
        test "$(stat -c %a "$file")" = 600
        test "$(wc -c < "$file")" -eq 44
        sha256sum "$file"
    '
}
original=$(credential)
publish "$first"
compose exec -T mosquitto sh -ec '
    test -z "${MQTT_PASSWORD+x}"
    test ! -e /run/secrets/mqtt_password
    test ! -e /mosquitto/log/mqtt_backend_password
    grep -q "^backend:[$]" /mosquitto/data/passwords
    grep -q "^alleycat:[$]" /mosquitto/data/passwords
'

deploy 'second-password'
test "$(credential)" = "$original"
publish 'second-password'
if publish "$first" 2>/dev/null; then
    echo "The previous MQTT password still works" >&2
    exit 1
fi
