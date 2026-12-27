#!/bin/sh
set -eu

# A saved address must never enable the LAN listener on an ordinary start.
export MQTT_VENUE_IP=192.168.1.10
normal=$(docker compose --env-file .env.example config)
if printf '%s\n' "$normal" | grep -Eq 'mqtt-certs|target: 8883'; then
    echo "Ordinary startup enabled venue MQTT" >&2
    exit 1
fi
venue=$(docker compose --env-file .env.example -f compose.yaml -f compose.venue.yaml config)
printf '%s\n' "$venue" | grep -q 'mqtt-certs:'
printf '%s\n' "$venue" | grep -q 'target: 8883'

# Exercise the issuer with a disposable CA and no access to the venue's keys.
docker run --rm -i --network none --entrypoint sh \
    -v "$PWD/scripts/issue-mqtt-cert.sh:/issue.sh:ro" postgres:18 -es <<'TEST'
mkdir /ca /broker
export MQTT_VENUE_IP=192.168.1.10
created=$(sh /issue.sh)
printf '%s\n' "$created" | grep -Fq '.mqtt-tls/ca.crt'
printf '%s\n' "$created" | grep -Fq 'Keep .mqtt-tls/ca.key private'
cp /ca/ca.crt /tmp/trusted.crt
cp /broker/server.crt /tmp/first.crt

# An ordinary redeployment must leave the certificate unchanged.
reused=$(sh /issue.sh 2>&1)
test -z "$reused"
cmp /tmp/first.crt /broker/server.crt

# Changing the address requires a new certificate signed by the original CA.
export MQTT_VENUE_IP=192.168.1.11
sh /issue.sh
openssl verify -CAfile /tmp/trusted.crt -verify_ip "$MQTT_VENUE_IP" /broker/server.crt

# Simulate a certificate entering the renewal window.
openssl req -new -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -noenc \
    -keyout /broker/server.key -CA /ca/ca.crt -CAkey /ca/ca.key \
    -subj "/CN=Test broker" -addext "subjectAltName=IP:$MQTT_VENUE_IP" \
    -days 1 -out /broker/server.crt
renewed=$(sh /issue.sh)
printf '%s\n' "$renewed" | grep -Fq 'Renewing it with the same CA'
openssl x509 -in /broker/server.crt -noout -checkend "$((30 * 86400))"
openssl verify -CAfile /tmp/trusted.crt -verify_ip "$MQTT_VENUE_IP" /broker/server.crt

# Keep the CA key and subject so only its time to expiry changes.
set_ca_lifetime() {
    openssl req -new -x509 -key /ca/ca.key -days "$1" \
        -subj "/CN=Alleycat venue MQTT CA" -addext "basicConstraints=critical,CA:TRUE" \
        -out /ca/ca.crt
}
set_ca_lifetime 60
warning=$(sh /issue.sh 2>&1)
printf '%s\n' "$warning" | grep -Fq 'venue CA expires on'

set_ca_lifetime 20
if failure=$(sh /issue.sh 2>&1); then
    echo "Venue startup accepted a CA expiring in 20 days" >&2
    exit 1
fi
printf '%s\n' "$failure" | grep -Fq 'Venue startup stopped'

cp /tmp/trusted.crt /ca/ca.crt
mv /ca/ca.key /tmp/missing.key
if sh /issue.sh 2>/dev/null; then
    echo "The issuer silently replaced an incomplete CA" >&2
    exit 1
fi
TEST
