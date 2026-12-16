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
```

Replace `POSTGRES_PASSWORD` in `.env` with a URL-safe local password, then
check the tools and configuration:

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

Local clients can connect to `127.0.0.1:1883`. Set `MQTT_PORT` in `.env` to
change the host port. Containers on the Compose network use `mosquitto:1883`.
The broker accepts anonymous connections, so the host port is limited to
loopback. Configure authentication before opening it to the field network.

Run `docker compose ps mosquitto` to check broker health. Mosquitto saves
persistent sessions, queued messages, and retained messages in the
`mosquitto-data` volume on clean shutdown and every 30 seconds. A crash can
lose changes since the last save. Clients must resume the same persistent
session to receive queued messages.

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
