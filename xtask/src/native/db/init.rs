use anyhow::{Context, Result, ensure};
use sqlx::migrate::Migrator;
use sqlx::postgres::{PgConnectOptions, PgConnection};
use sqlx::{ConnectOptions, Connection, Executor};
use std::{env, process::Command};

use crate::project::project_root;

pub fn run() -> Result<()> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(initialize())
}

fn setting(name: &str, default: &str) -> String {
    env::var(name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_owned())
}

async fn initialize() -> Result<()> {
    let port: u16 = setting("POSTGRES_PORT", "5432")
        .parse()
        .context("POSTGRES_PORT must be a TCP port number")?;
    ensure!(port != 0, "POSTGRES_PORT must be greater than zero");
    let app_user = setting("APP_USER", "app");
    let password = setting("APP_USER_PWD", "secret");
    let database = setting("APP_DB_NAME", "alleycat");
    let app = PgConnectOptions::new()
        .host("127.0.0.1")
        .port(port)
        .username(&app_user)
        .password(&password)
        .database("postgres")
        .disable_statement_logging();

    let manage_container = setting("SKIP_DOCKER", "").is_empty();
    let maintenance_options = if manage_container {
        let admin = setting("SUPERUSER", "postgres");
        let admin_password = setting("SUPERUSER_PWD", "password");
        start_postgres(port, &admin, &admin_password)?;
        app.clone().username(&admin).password(&admin_password)
    } else {
        app.clone()
    };
    let mut maintenance = PgConnection::connect_with(&maintenance_options)
        .await
        .context("could not connect to the PostgreSQL maintenance database")?;
    // CREATE DATABASE runs outside a transaction. Serialize concurrent init
    // commands until the role and database exist, then release the lock by closing.
    maintenance
        .execute("SELECT pg_advisory_lock(hashtextextended('alleycat native db init', 0))")
        .await?;
    if manage_container {
        ensure_app_role(&mut maintenance, &app_user, &password).await?;
    }

    let create_database: Option<String> = sqlx::query_scalar(
        "SELECT format('CREATE DATABASE %I OWNER %I', $1::text, $2::text)
         WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname = $1)",
    )
    .bind(&database)
    .bind(&app_user)
    .fetch_optional(&mut maintenance)
    .await?;
    if let Some(statement) = create_database {
        maintenance
            .execute(statement.as_str())
            .await
            .context("could not create the development database")?;
    }
    maintenance.close().await?;

    let mut connection = PgConnection::connect_with(&app.database(&database))
        .await
        .context("could not connect to the development database as the application role")?;
    Migrator::new(project_root()?.join("migrations"))
        .await?
        .run(&mut connection)
        .await
        .context("could not migrate the development database")?;
    println!("Development database {database} is ready on 127.0.0.1:{port}.");
    Ok(())
}

fn start_postgres(port: u16, admin: &str, admin_password: &str) -> Result<()> {
    let status = Command::new("docker")
        .current_dir(project_root()?)
        .args([
            "compose",
            "-f",
            "xtask/src/native/db/compose.yaml",
            "up",
            "-d",
            "--wait",
            "--wait-timeout",
            "60",
        ])
        .env("POSTGRES_PORT", port.to_string())
        .env("SUPERUSER", admin)
        .env("SUPERUSER_PWD", admin_password)
        .status()
        .context("could not run Docker Compose")?;
    ensure!(
        status.success(),
        "could not start the native PostgreSQL container"
    );

    Ok(())
}

async fn ensure_app_role(
    connection: &mut PgConnection,
    app_user: &str,
    password: &str,
) -> Result<()> {
    let create_role: Option<String> = sqlx::query_scalar(
        "SELECT format('CREATE ROLE %I LOGIN CREATEDB PASSWORD %L', $1::text, $2::text)
             WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = $1)",
    )
    .bind(app_user)
    .bind(password)
    .fetch_optional(&mut *connection)
    .await?;
    if let Some(statement) = create_role {
        connection
            .execute(statement.as_str())
            .await
            .map_err(|_| anyhow::anyhow!("could not create the application role"))?;
    }
    Ok(())
}
