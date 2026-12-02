# Contributing

## Requirements

- [Docker with Docker Compose](https://docs.docker.com/get-started/get-docker/)
- [Rustup](https://rustup.rs/)


## Set up local development

Install [Rustup](https://rustup.rs/) and [Docker with Compose](https://docs.docker.com/get-started/get-docker/).
Start Docker, then run these commands from the repository root:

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
