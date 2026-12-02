# Contributing

## Requirements

- [Docker with Docker Compose](https://docs.docker.com/get-started/get-docker/)
- [Rustup](https://rustup.rs/) provides Cargo and installs the Rust version pinned in
  [rust-toolchain.toml](rust-toolchain.toml) on first use.

## Set up local development

After cloning the repository, start Docker and run these commands from the repository root:

```bash
cargo xtask native db init
cargo test
```

The first command starts PostgreSQL 18 on `127.0.0.1:5432`, creates the
`alleycat` database, and applies the migrations. Run it again after pulling new
migrations. It keeps your local data. The tests create their own databases on
the same PostgreSQL server.

To run the API locally:

```bash
cargo run
```

With the server running, use a second terminal to check its health:

```bash
curl -i http://localhost:8000/health_check
```

A healthy server returns `200 OK`. The [API reference](docs/api.md) links to
the HTTP endpoints, device messages, and OpenAPI specification for your running server.

## Changing the server

- For design choices and their rationale, start with the [architecture decisions](docs/adr/README.md).
- For HTTP API changes, update the OpenAPI annotations on the affected routes.
  For device message changes, update the comments in [the protobuf definition](proto/device_api.proto).
  Follow the [documentation maintenance guide](xtask/src/docs/README.md) to regenerate and check the device reference.
- For database changes, edit the [root schema](schema.sql) and follow the
  [migration guide](docs/database-migrations.md). CI checks that applying the migrations produces that schema.

## Database connections and CI

API database connections limit each lock wait to 3 seconds and each SQL statement
to 10 seconds. PostgreSQL terminates connections left idle in an open transaction
for 30 seconds. These defaults are set in `src/startup.rs` for the API pool;
migration and maintenance connections do not inherit them from the application.

CI test and coverage jobs use PostgreSQL 18, matching Compose and database
documentation generation. After the service passes its TCP health check, both
jobs run `scripts/setup_ci_db.sh` to install SQLx CLI 0.8.6, create the application
role, and migrate a fresh `alleycat` database. The script exports `DATABASE_URL`
through `GITHUB_ENV` for subsequent checks.

### SQL query checking

Prefer SQLx macros for static application queries. Document runtime-query
exceptions and the SQL guarantee behind any non-null override.

To refresh query metadata, use SQLx CLI 0.8.6 and set `DATABASE_URL` to a
disposable local database with all migrations applied:

```bash
SQLX_OFFLINE=false cargo sqlx prepare --workspace -- --all-targets
```

Include the `.sqlx/` changes in your commit. CI checks freshness and offline
compilation. Avoid `scripts/prepare_sqlx.sh`: it resets the development database.

## Running the deployed stack

To run the API and PostgreSQL together in Docker, follow the
[local deployment guide](docs/deploy.md#deploy-locally). It covers configuration,
network access, and loading sample players and matches. The
[local stack commands](docs/deploy.md#manage-the-local-stack) cover logs,
rebuilds, and when a disposable database needs a reset.

For a shared deployment, see [remote deployment and database](docs/deploy.md#remote-deployment-and-database)
for health checks and migration commands, and [database backups and recovery](docs/database-backups.md)
for backup and restore instructions.
