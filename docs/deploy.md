# Deploying

This guide runs the API, PostgreSQL, and the Mosquitto MQTT broker on one
machine with Docker Compose.

> This deployment publishes an unauthenticated API on port `8000`. Use it only
> on a trusted network; do not expose it directly to the internet.

## Requirements

- [Docker with Docker Compose](https://docs.docker.com/get-started/get-docker/)
- [Rustup](https://rustup.rs/), which provides Cargo

You do not need Rust experience to deploy Alleycat. Rust is required to run the
repository's task interface. The repository selects Rust `1.100.1`
automatically; the first Cargo command may download that toolchain and compile
the task program.

## Deploy locally

After cloning the repository, run these commands from its root.

Create the local configuration:

```bash
cp .env.example .env
chmod 600 .env
```

Set `POSTGRES_PASSWORD` to a URL-safe database password and `MQTT_PASSWORD`
to a separate password for the RDNs. The stack creates the server password
automatically.

Check the tools and configuration:

```bash
cargo xtask stack doctor
```

Build and start the containers:

```bash
cargo xtask stack start
```

Confirm that the API is running:

```bash
curl -i http://localhost:8000/health_check
```

A healthy API returns `200 OK`. If you changed `APP_PORT`, use that port in the
health-check URL. To add repeatable sample players, quickdraw matches, and device
logs:

```bash
cargo xtask stack db seed
```

The seed creates a development event and selects it only if no event is active.
It adds Hunter and Bounty teams with stable UUIDs; reseeding preserves their
names and existing player memberships. It also adds Allegiance and Faction
choices for that development event, preserving renamed choices and existing
affiliation assignments when rerun.

On a fresh development event, the seed provides 50 players and 123 quickdraw
matches for metagame integration testing. Two players have 20 matches each,
five have 15, thirty-two have 4, one has 3, and ten have none. All opponent
pairings are unique. This is the largest match total that fits that player
distribution. All matches count toward the scoreboard on a fresh seed, with
varied draw times and winners. Rerunning the seed preserves saved match results,
timestamps, and team snapshots. It leaves scoring settings and periods alone.
Existing players and matches can make the event totals larger than these fixtures.


## MQTT broker

RDNs use native MQTT over TLS at the venue and secure WebSockets through
Cloudflare. Both connections carry MQTT messages on the same topics. By
default, Compose publishes the broker's ports only on the host's loopback
address.

Local tools can use the same credentials over TCP at `127.0.0.1:1883`. Set
`MQTT_PORT` in `.env` to change the host port. Containers use `mosquitto:1883`.
Keep this listener private.

Run `docker compose ps mosquitto` to check broker health. Mosquitto saves
persistent sessions, queued messages, and retained messages in the
`mosquitto-data` volume on clean shutdown and every 30 seconds. A crash can
lose changes since the last save. Clients must resume the same persistent
session to receive queued messages.

### Connect RDNs

For firmware setup and a connection test, see
[Connect an ESP32 to Alleycat over MQTT](interfacing.md#connect-an-esp32-to-alleycat-over-mqtt).

Both startup commands create or update the shared `alleycat` account on the MQTT broker
using `MQTT_PASSWORD` from `.env`. An exported `MQTT_PASSWORD` in your shell
takes precedence. A temporary container hashes the password. Only the hash
goes to the broker.

Give each RDN the username `alleycat`, the password for its server and a unique
MQTT client ID, such as `rdn-a1b2c3d4e5f6`. Keep the ID stable across
reconnects and reboots. If two devices use the same ID, Mosquitto disconnects
the first one. Adding a device requires no changes on the server.

The broker allows anonymous clients to read only the broker version for
health checks. The shared login can publish pings and read pongs for any
RDN. Only the server login, `backend`, can read pings and publish pongs.
Other topics are denied. Client IDs select a reply topic and grant no privileges.

On first startup, the setup container generates a random backend password
in the private `mqtt-backend` volume. The Rust server mounts it read-only.
Mosquitto receives only the hash. Restarts and RDN password changes reuse
the same server password. Removing the volume causes the next stack start
to generate a new one.

Outside Compose, leave both MQTT settings unset to run HTTP alone. To enable
MQTT, set `APP_MQTT__URL=mqtt://127.0.0.1:1883` and point
`APP_MQTT__PASSWORD_FILE` at a private file containing the backend password.
The file defaults to `/run/secrets/mqtt_backend_password`. An unreadable or
empty file prevents startup. If the broker goes offline, HTTP stays available
while the server retries the MQTT connection.

To rotate the password, change `MQTT_PASSWORD` in `.env` and rerun the same
`cargo xtask stack start` or `cargo xtask stack start venue` command. Update
every device that uses the login. The new password applies on the next
connection. Devices already connected can stay connected until they disconnect.

#### Verify the echo service

Export the RDN password as `MQTT_PASSWORD` and replace the example addresses
with your own. The probe simulates one RDN per address. It subscribes all
clients before sending any pings, checks the reply bytes and reports the
round-trip time for each client. Use a single address to test one transport.

```sh
cargo xtask mqtt probe mqtts://192.168.1.X:8883 wss://api.example.org/mqtt --ca .mqtt-tls/ca.crt
```

For a disposable local test, run `cargo xtask mqtt test` with Docker
running. It tests TLS and loopback WebSockets, restarts only its own broker
and checks for stale and forged replies after stopping its server.

#### At the venue

Connect the server to the venue network and prepare `.env` as described in
[Deploy locally](#deploy-locally). On the Mac or Linux server running Docker,
start the stack with this command.

```bash
cargo xtask stack start venue
```

The command looks for a single private IPv4 address on an active Ethernet
or Wi-Fi interface, starts the broker and prints the URL for the RDNs.
It doesn't save the detected address in `.env`. Use this command each time
you deploy at the venue.

If the server has multiple addresses or uses an interface the command
doesn't recognize, choose the address the RDNs can reach. For example,
a Linux server might have its LAN address on a network bridge.

```bash
MQTT_VENUE_IP=192.168.1.10 cargo xtask stack start venue
```

To reuse an address, set `MQTT_VENUE_IP` in `.env`. A value exported in your
shell takes precedence. Only `cargo xtask stack start venue` uses this
override. Ordinary stack starts keep MQTT on localhost even with a saved IP.

On first use, the venue deployment creates a private certificate authority
(CA) and signs a broker certificate for the selected IP. When `xtask` creates
a new CA, it reminds you to share the public certificate with the firmware
team. Certificate generation works offline with the stack images already
available.

1. Give the firmware team the venue login and **only the public certificate**
   `.mqtt-tls/ca.crt` from the repository root.
   Never distribute `.mqtt-tls/ca.key` to devices.
2. Configure each RDN to trust that CA and connect to the printed URL,
   such as `mqtts://192.168.1.10:8883`. Verify the certificate against the configured
   IP and set the device clock before checking validity dates. Each RDN still
   needs the venue login and a unique client ID.

Back up `.mqtt-tls/` securely. It survives a stack database reset and is
excluded from Git, Docker builds and database backups. Restore it before
starting on a replacement host so existing devices keep trusting the broker.
If the broker has a certificate but the CA certificate or its matching
private key is missing, startup stops. Restore the CA from backup.

Each venue start through `xtask` checks the one-year broker certificate and
reloads Mosquitto. It replaces the certificate when the IP changes, when
the certificate is invalid or missing, or within 30 days of expiry. Run the
command before each event and at least once during the renewal window for
a continuously running venue. Routine broker certificate renewal leaves
the CA unchanged.

When the ten-year CA has 90 days or less remaining, venue startup prints
its expiry date. Replace the CA and distribute its new public certificate
to every RDN before the final 30 days. With 30 days or less remaining,
venue startup stops. These checks run only when you start the venue stack.

Address detection runs only at startup. If the router changes the server's
IP, update or remove any `MQTT_VENUE_IP` override. Run
`cargo xtask stack start venue` again and give the RDNs the new URL. The
new broker certificate uses the same CA, so the RDNs keep their existing
trust certificate.

Run `cargo xtask stack start` to return to normal deployment mode and
disable local network access to MQTT.

#### Through Cloudflare

Run `cargo xtask stack start`. On the API hostname, add a tunnel rule for
path `^/mqtt$` pointing to `http://127.0.0.1:9001` before the general API
rule. If you set `MQTT_WS_PORT`, use that port in the rule. Cloudflare handles
TLS and forwards WebSocket connections to Mosquitto on the same host.
The rule stays in place across deployments.

Connect the RDN to `wss://<api-hostname>/mqtt` on port 443. Verify the
server certificate and hostname. If verification fails, keep the connection
closed and report the error.

## Manage the local stack

```bash
# Follow API logs.
cargo xtask stack logs

# Stop the containers while preserving PostgreSQL and MQTT data.
docker compose stop

# Build and start (checks whether a database reset is required).
cargo xtask stack start
```

`stack logs` streams raw app logs without Compose colors or prefixes. You can
pipe them to a tool of your choice. For readable formatting with Bunyan:

```bash
cargo install bunyan # Optional, one-time installation.
cargo xtask stack logs | bunyan
```

Press Ctrl+C to stop following logs; the app keeps running.

`stack start` checks prerequisites, builds the images, and starts PostgreSQL to
check migration status before starting the rest of the stack. A fresh database
is migrated automatically. Startup uses SQLx statuses: only pending migrations
are treated as fresh; a mix of installed and pending migrations blocks startup
and asks you to run `cargo xtask stack db reset`.
If the database is up to date, startup preserves its data.
After pulling or changing application code, run:

```bash
cargo xtask stack start
```

PostgreSQL data remains in a Docker volume when the containers stop.
To delete both PostgreSQL and MQTT data, rebuild the stack, apply all
migrations, and load sample data, run:

```bash
cargo xtask stack db reset
```

This requires typing `reset` to confirm and does not make a backup. Use it only
for disposable local data. Updates with new migrations require this reset;
updates without pending migrations only need `cargo xtask stack start`.

`scripts/delete_local_instance.sh` asks for confirmation, backs up app logs and
PostgreSQL, and then deletes the local containers and both data volumes.
The backup excludes MQTT data.


## Remote deployment and database

Set `REMOTE_DB_URL` (the DigitalOcean PostgreSQL connection URL, including its
SSL options) and `REMOTE_DEPLOY_URL` (the deployed API base URL) in `.env`.
Shell variables override `.env`; cloud commands never use the local
`DATABASE_URL` or `POSTGRES_*` settings.

```bash
cargo xtask cloud status      # Check the deployed API's health (requires curl).
cargo xtask cloud db info     # Show installed and pending migrations.
cargo xtask cloud db migrate  # Apply pending migrations without resetting data.
```

Remote database commands require Docker. Migration, info, seed and reset build
`Dockerfile.migrations` using cached layers, then run its tools against
`REMOTE_DB_URL`. The same
Dockerfile serves local Compose migrations; the application Dockerfile no
longer includes the migration tools. Connection credentials are passed at
runtime, not baked into the image.

For disposable remote databases only:

```bash
cargo xtask cloud db seed   # Insert or update sample data.
cargo xtask cloud db reset  # Delete application data and reapply migrations.
```

Both commands require typing the database name to confirm. For automation,
set `CONFIRM_REMOTE_DB_SEED` or `CONFIRM_REMOTE_DB_RESET` in the shell to the
exact database name. Reset does not back up or seed data. Never use reset
for routine deployment or verification.

### Back up and recover the database

See [database backups and recovery](database-backups.md) for whole-database
SQL backups and restoration into an empty remote or local database.
