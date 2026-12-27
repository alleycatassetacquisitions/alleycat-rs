# MQTT transport

- Status: Accepted

At the venue, RDNs use native MQTT over TLS at the server's current LAN IP. A private
certificate authority (CA) lets devices verify the broker without internet
access or local DNS. Devices trust the CA so the server can renew its
certificate or change IP without distributing a new certificate to every RDN.

For remote access, RDNs use MQTT over secure WebSockets. This lets them
share the API hostname and use the existing Cloudflare tunnel without
running a Cloudflare client on each device. The MQTT topics and payloads
stay the same across both transports.

RDNs share a login so operators can add devices without
registering them on the broker. Each RDN supplies a stable, unique client ID
for its MQTT session. Any device with the login can claim another device's
ID, and revoking access requires rotating the shared password.

The Rust server uses a separate login so an RDN cannot publish its own
server replies. The broker grants access by login, since the client chooses
its own ID. Echo probes run independently of events so operators can check
connectivity before registration opens.

## References

- [Broker setup](../deploy.md#mqtt-broker)
- [Cloudflare Tunnel protocols](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/routing-to-tunnel/protocols/)
