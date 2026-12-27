//! Dispatch Compose workflows; leave working startup and doctor behavior intact.

use anyhow::Result;
use clap::Subcommand;

mod db;
mod delete;
mod doctor;
mod logs;
mod migration_check;
mod start;
mod venue;

#[derive(Subcommand)]
pub enum StartTarget {
    /// Publish MQTT over TLS on the detected LAN IP or MQTT_VENUE_IP.
    Venue,
}

#[derive(Subcommand)]
pub enum Command {
    /// Check requirements for the local Compose stack.
    Doctor,
    /// Build and start the local Compose stack.
    Start {
        #[command(subcommand)]
        target: Option<StartTarget>,
    },
    /// Back up and delete the local stack and its volume (not implemented yet).
    Delete,
    /// Follow API logs (log backups are not implemented yet).
    Logs {
        #[command(subcommand)]
        command: Option<logs::Command>,
    },
    /// Database commands
    Db {
        #[command(subcommand)]
        command: db::Command,
    },
}

pub fn run(command: Command) -> Result<()> {
    match command {
        Command::Doctor => doctor::run(),
        Command::Start { target } => start::run(target),
        Command::Delete => delete::run(),
        Command::Logs { command } => logs::run(command),
        Command::Db { command } => db::run(command),
    }
}
