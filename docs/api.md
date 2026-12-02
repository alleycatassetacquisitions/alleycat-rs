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
