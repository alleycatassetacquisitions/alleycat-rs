# API documentation

The running server provides the API reference for its version:

- [HTTP API documentation](http://localhost:8000/docs) — endpoints, request and
  response formats, validation, and errors.
- [Device API documentation](http://localhost:8000/docs/device-apis) — protobuf
  messages, fields, and validation requirements.
- [OpenAPI specification](http://localhost:8000/openapi.json) — the
  machine-readable HTTP contract.

These links use the default local address. Use your server's host and configured
port for another deployment, or open its home page for documentation links.
HTTP contracts are maintained in the route OpenAPI annotations; device message
contracts are maintained in the `.proto` comments. This README covers setup and
operations rather than duplicating that reference.

For regeneration and CI checks, see [documentation maintenance](../xtask/src/docs/README.md).

## MQTT topics

Edit the [AsyncAPI source](mqtt.asyncapi.json) for the [MQTT reference](http://localhost:8000/docs/mqtt).
The operations describe the Rust server’s perspective. The MQTT bindings
carry QoS and retain settings. The small HTML renderer keeps the topic
parameters, delivery settings and example visible together offline.

See [documentation maintenance](../xtask/src/docs/README.md#mqtt-topics) for generation and CI checks.

For a Protobuf topic, set the message content type to `application/protobuf`
and use message `externalDocs.url` to link to the generated message anchor
such as `/docs/device-apis#alleycat.device.DevicePlayerResponse`. AsyncAPI
can express that link. Extend the echo renderer to display it when adding
the first such topic. Keep field definitions and validation in the proto.
