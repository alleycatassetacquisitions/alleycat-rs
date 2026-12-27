#!/bin/sh
set -eu
umask 077

case "$MQTT_VENUE_IP" in
    ''|0.0.0.0|*[!0-9.]*) echo "Set MQTT_VENUE_IP to the venue server's IPv4 address" >&2; exit 1 ;;
esac

# Only the issuer mounts /ca. Keep the trust root across Compose volume resets.
if [ ! -e /ca/ca.crt ] && [ ! -e /ca/ca.key ] && [ ! -e /broker/server.crt ]; then
    openssl req -new -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -noenc \
        -subj "/CN=Alleycat venue MQTT CA" -days 3650 \
        -addext "basicConstraints=critical,CA:TRUE,pathlen:0" \
        -addext "keyUsage=critical,keyCertSign,cRLSign" \
        -keyout /ca/ca.key -out /ca/ca.crt
    chmod 644 /ca/ca.crt
    echo "New venue CA created. Give the firmware team .mqtt-tls/ca.crt for every RDN."
    echo "Keep .mqtt-tls/ca.key private."
fi

check_pair() {
    openssl pkey -in "$1.key" -pubout -out /tmp/key.pub &&
        openssl x509 -in "$1.crt" -pubkey -noout -out /tmp/cert.pub &&
        cmp -s /tmp/key.pub /tmp/cert.pub
}

if ! check_pair /ca/ca; then
    echo "Restore the venue CA key and certificate or provision a new CA on the RDNs." >&2
    exit 1
fi

renew_before=$((30 * 86400))
if ! openssl x509 -in /ca/ca.crt -noout -checkend "$((90 * 86400))" >/dev/null; then
    expiry=$(openssl x509 -in /ca/ca.crt -noout -enddate -dateopt iso_8601)
    echo "Warning: the venue CA expires on ${expiry#notAfter=}." >&2
    echo "Replace the CA and give the firmware team the new public .mqtt-tls/ca.crt for every RDN." >&2
    if ! openssl x509 -in /ca/ca.crt -noout -checkend "$renew_before" >/dev/null; then
        echo "Venue startup stopped. The CA has expired or expires within 30 days." >&2
        exit 1
    fi
fi

verify_server() {
    openssl verify -CAfile /ca/ca.crt -purpose sslserver -verify_ip "$MQTT_VENUE_IP" "$1"
}

if check_pair /broker/server 2>/dev/null &&
    verify_server /broker/server.crt >/dev/null 2>&1; then
    if openssl x509 -in /broker/server.crt -noout -checkend "$renew_before" >/dev/null; then
        exit 0
    fi
    echo "The broker certificate expires within 30 days. Renewing it with the same CA."
fi

openssl req -new -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -noenc \
    -CA /ca/ca.crt -CAkey /ca/ca.key -days 365 \
    -subj "/CN=Alleycat venue MQTT" -addext "subjectAltName=IP:$MQTT_VENUE_IP" \
    -addext "basicConstraints=critical,CA:FALSE" -addext "extendedKeyUsage=serverAuth" \
    -keyout /tmp/server.key -out /tmp/server.crt
verify_server /tmp/server.crt >/dev/null

# The Mosquitto image runs as uid 1883.
install -o 1883 -m 600 /tmp/server.key /broker/server.key
install -o 1883 -m 644 /tmp/server.crt /broker/server.crt
