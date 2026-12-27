# Interfacing

## Connect an ESP32 to Alleycat over MQTT

One firmware build can connect at the venue or remotely. Use an MQTT client
that supports both TLS and secure WebSockets, such as
[ESP-MQTT](https://docs.espressif.com/projects/esp-mqtt/en/stable/esp32/).
The client handles WebSocket framing. Your topics, payloads and message
handlers stay the same.

Ask the [broker operator](deploy.md#connect-rdns) for the shared login and
the venue and remote addresses. Save each address with its trust settings
so the operator can switch profiles without reflashing the ESP32.

| Profile | Broker URL | How to verify the broker |
| --- | --- | --- |
| Venue | `mqtts://192.168.1.10:8883` | Replace the example IP with the venue server's address. Verify it using the venue's public CA certificate (`ca.crt`). |
| Remote | `wss://<api-hostname>/mqtt` | Use the API hostname, port 443 and path `/mqtt`. Verify the hostname using the ESP32's public CA bundle. |

1. Connect to Wi-Fi or Ethernet and set the device clock so TLS can check
   certificate dates. At an offline venue, use a local time source.
2. Give each device a unique MQTT client ID, such as `rdn-02`. Reuse it after
   reboots. Two devices using the same ID will disconnect each other.
3. Start the MQTT client with the selected profile, its username and password,
   and the device's client ID. Keep passwords out of source control. No client
   certificate is required. If certificate verification fails, check the
   clock, address and trusted CA before retrying.
4. Once connected, subscribe to the topics you need. After a reconnect,
   restore any subscriptions the broker didn't preserve.

### Check the Rust server

A connection acknowledgment only confirms that Mosquitto accepted your login.
Use the [MQTT echo reference](http://localhost:8000/docs/mqtt) on your API host
to test the server. For example, on `rdn-02` with ESP-MQTT:

1. Subscribe to `test/rdn-02/pong` at QoS 0. Wait for the matching
   `MQTT_EVENT_SUBSCRIBED` before sending anything.
2. Generate a fresh 16-byte nonce, record the local time, then call
   `esp_mqtt_client_publish(client, "test/rdn-02/ping", (const char *)nonce, 16, 0, 0)`.
3. On `MQTT_EVENT_DATA`, check the topic, length and all 16 bytes. Ignore
   unrelated replies. If nothing matches within five seconds, report a timeout
   and retry with a new nonce. Repeat on both connection profiles.

## API documentation

See [API documentation](api.md).

## Database documentation

The [root schema.sql](../schema.sql) defines the database. CI verifies that the migrations produce this schema.

See [Create a migration](database-migrations.md) for the contributor workflow and local checks.

## Architecture decisions

[Architecture decision records](adr/README.md) explain significant design
choices, their rationale, and tradeoffs.
