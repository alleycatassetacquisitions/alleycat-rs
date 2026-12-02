# Native development

API database connections limit each lock wait to 3 seconds and each SQL statement
to 10 seconds. PostgreSQL terminates connections left idle in an open transaction
for 30 seconds. These defaults are set in `src/startup.rs` for the API pool;
migration and maintenance connections do not inherit them from the application.

For API development outside Compose, initialize the standalone development
database and run the server:

```bash
scripts/init_db.sh
cargo run
```

Run the test suite with:

```bash
cargo test
```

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
