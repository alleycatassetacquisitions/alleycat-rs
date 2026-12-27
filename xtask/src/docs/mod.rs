mod mqtt;
mod proto;

use anyhow::Result;
use clap::Subcommand;

#[derive(Subcommand)]
pub enum Command {
    /// Generate the MQTT topic reference from AsyncAPI.
    Mqtt {
        /// Report stale output without rewriting it.
        #[arg(long)]
        check: bool,
    },
    /// Generate the self-hosted device API reference directly from .proto files.
    Proto {
        /// Fail if the generated reference is stale; do not rewrite it.
        #[arg(long)]
        check: bool,
    },
}

pub fn run(command: Command) -> Result<()> {
    match command {
        Command::Mqtt { check } => mqtt::generate(check),
        Command::Proto { check } => proto::generate(check),
    }
}

fn publish(kind: &str, path: &str, html: String, check: bool) -> Result<()> {
    let destination = crate::project::project_root()?.join(path);
    if check {
        if std::fs::read_to_string(&destination).ok().as_deref() != Some(html.as_str()) {
            anyhow::bail!("{path} is stale. Run cargo xtask docs {kind}");
        }
        println!("{path} is current.");
    } else {
        std::fs::create_dir_all(destination.parent().unwrap())?;
        std::fs::write(&destination, html)?;
        println!("Generated {}", destination.display());
    }
    Ok(())
}
