use crate::configuration::{DatabaseSettings, Settings};
use crate::mqtt;
use crate::routes::{self, VersionInfo, configure_documentation};
use actix_web::dev::Server;
use actix_web::{App, HttpServer, web};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::net::TcpListener;
use tracing_actix_web::TracingLogger;
use utoipa_actix_web::AppExt;

pub fn get_connection_pool(configuration: &DatabaseSettings) -> PgPool {
    // Apply these defaults to every API connection, including replacements.
    // Migration and maintenance connections use the base options separately.
    let options = configuration.connection_options().options([
        ("lock_timeout", "3s"),
        ("statement_timeout", "10s"),
        ("idle_in_transaction_session_timeout", "30s"),
    ]);
    PgPoolOptions::new().connect_lazy_with(options)
}

pub fn run(listener: TcpListener, db_pool: PgPool) -> Result<Server, std::io::Error> {
    let db_pool = web::Data::new(db_pool);
    let version = web::Data::new(VersionInfo::from_environment());
    let server = HttpServer::new(move || {
        let (app, api) = App::new()
            .wrap(TracingLogger::default())
            .into_utoipa_app()
            .configure(routes::configure)
            .split_for_parts();
        app.configure(|config| configure_documentation(config, api))
            .app_data(db_pool.clone())
            .app_data(version.clone())
    })
    .listen(listener)?
    .run();
    Ok(server)
}

pub struct Application {
    port: u16,
    http: Server,
    mqtt: Option<mqtt::Server>,
}

impl Application {
    pub async fn build(configuration: Settings) -> Result<Self, std::io::Error> {
        let mqtt = configuration.mqtt.map(mqtt::Server::build).transpose()?;
        let connection_pool = get_connection_pool(&configuration.database);
        let address = format!(
            "{}:{}",
            configuration.application.host, configuration.application.port
        );
        let listener = TcpListener::bind(address)?;
        let port = listener.local_addr().unwrap().port();
        let http = run(listener, connection_pool)?;
        Ok(Self { port, http, mqtt })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub async fn run_until_stopped(self) -> Result<(), std::io::Error> {
        let Some(mut mqtt) = self.mqtt else {
            return self.http.await;
        };

        // Actix handles process signals. Keep MQTT available while HTTP drains.
        tokio::select! {
            result = self.http => {
                mqtt.disconnect().await;
                result
            }
            result = mqtt.run() => result,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::configuration::{MqttSettings, get_configuration};

    #[tokio::test]
    async fn missing_mqtt_credentials_fail_before_binding_http() {
        let mut settings = get_configuration().unwrap();
        settings.application.host = "invalid host".into();
        settings.mqtt = Some(MqttSettings {
            url: "mqtt://127.0.0.1:1883".into(),
            password_file: std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()),
        });
        let Err(error) = Application::build(settings).await else {
            panic!("application started without MQTT credentials");
        };
        assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    }
}
