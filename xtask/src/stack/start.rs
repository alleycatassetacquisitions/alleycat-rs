use super::StartTarget;
use crate::env::read_project_env;
use crate::project::project_root;
use anyhow::{Context, Result, bail};
use std::process::{Command, Stdio};

pub(super) fn run(target: Option<StartTarget>) -> Result<()> {
    super::doctor::run()?;

    let project_root = project_root()?;
    let values = read_project_env()?;
    let venue_ip = match target {
        None => None,
        Some(StartTarget::Venue) => Some(super::venue::resolve_ip(
            values.get("MQTT_VENUE_IP").map(String::as_str),
        )?),
    };

    let compose = || {
        let mut command = Command::new("docker");
        command.arg("compose").current_dir(project_root);
        if let Some(ip) = venue_ip {
            command
                .args(["-f", "compose.yaml", "-f", "compose.venue.yaml"])
                .env("MQTT_VENUE_IP", ip.to_string());
        }
        command
    };

    let status = compose()
        .arg("build")
        .status()
        .context("could not run Docker Compose build")?;

    if !status.success() {
        bail!("Docker Compose build failed with {status}");
    }

    // Start only PostgreSQL so no migrations run before the reset policy check.
    let status = compose()
        .args(["up", "-d", "--wait", "postgres"])
        .status()
        .context("could not start PostgreSQL for migration checks")?;
    if !status.success() {
        bail!("PostgreSQL startup failed with {status}");
    }

    super::migration_check::run(compose())?;

    let _ = compose()
        .args(["rm", "-f", "migrate"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    let status = compose()
        .args(["up", "-d", "--wait"])
        .status()
        .context("could not run Docker Compose")?;
    // Detached startup hides the issuer's reminders, including expiry errors.
    if venue_ip.is_some()
        && !compose()
            .args(["logs", "--no-log-prefix", "mqtt-certs"])
            .status()
            .is_ok_and(|status| status.success())
    {
        eprintln!("Could not read the venue certificate notices.");
    }

    // Remove only the stopped setup containers. Their output lives in volumes.
    let mut cleanup = compose();
    cleanup.args(["rm", "-f", "mqtt-password"]);
    if venue_ip.is_some() {
        cleanup.arg("mqtt-certs");
    }
    if !cleanup.status().is_ok_and(|status| status.success()) {
        eprintln!("Could not remove the stopped MQTT setup containers.");
    }

    if !status.success() {
        bail!("Docker Compose failed with {status}");
    }

    // Compose can update the password file and TLS certificate without
    // recreating an already running broker.
    let status = compose()
        .args(["exec", "-T", "mosquitto", "sh", "-ec", "kill -HUP 1"])
        .status()
        .context("could not reload Mosquitto")?;
    if !status.success() {
        bail!("Mosquitto reload failed with {status}");
    }

    if let Some(ip) = venue_ip {
        println!("Venue MQTT: mqtts://{ip}:8883");
    }

    let app_port = values
        .get("APP_PORT")
        .filter(|port| !port.is_empty())
        .map_or("8000", String::as_str);

    println!("Local instance is starting.");
    println!("Health check: curl -i http://localhost:{app_port}/health_check");
    println!("API logs: cargo xtask stack logs");

    Ok(())
}
