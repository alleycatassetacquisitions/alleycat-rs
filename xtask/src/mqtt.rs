use crate::project::project_root;
use anyhow::{Context, Result, bail, ensure};
use clap::Subcommand;
use mqtt5::{ConnectOptions, Message, MqttClient, ProtocolVersion};
use std::{env, fs, net::TcpListener, path::PathBuf, process, time::Duration};
use tokio::{
    sync::mpsc,
    time::{Instant, timeout, timeout_at},
};
use url::Url;
use uuid::Uuid;

#[derive(Subcommand)]
pub enum Command {
    /// Measure an echo round trip for each address using a distinct RDN ID.
    Probe {
        #[arg(required = true)]
        urls: Vec<Url>,
        /// Venue CA certificate for mqtts:// connections.
        #[arg(long, default_value = ".mqtt-tls/ca.crt")]
        ca: PathBuf,
        /// Client ID prefix. The probe appends -0, -1, etc.
        #[arg(long)]
        prefix: Option<String>,
        #[arg(long, hide = true)]
        offline: bool,
    },
    /// Test the Rust server against a disposable local Mosquitto broker.
    Test,
}

pub fn run(command: Command) -> Result<()> {
    match command {
        Command::Test => {
            // Docker can reassign an ephemeral host port on broker restart.
            let mqtt = TcpListener::bind("127.0.0.1:0")?;
            let http = TcpListener::bind("127.0.0.1:0")?;
            let mqtt_port = mqtt.local_addr()?.port();
            let http_port = http.local_addr()?.port();
            drop((mqtt, http));
            let status = process::Command::new("sh")
                .current_dir(project_root()?)
                .arg("scripts/test_mqtt_echo.sh")
                .env("MQTT_PORT", mqtt_port.to_string())
                .env("HTTP_TEST_PORT", http_port.to_string())
                .env("XTASK", env::current_exe()?)
                .status()?;
            ensure!(status.success(), "MQTT integration test failed: {status}");
            Ok(())
        }
        Command::Probe {
            urls,
            ca,
            prefix,
            offline,
        } => {
            let prefix = prefix
                .unwrap_or_else(|| format!("probe-{}", &Uuid::new_v4().simple().to_string()[..10]));
            ensure!(
                !prefix.is_empty() && !prefix.contains(['/', '+', '#']),
                "invalid RDN ID prefix"
            );
            let password = env::var("MQTT_PASSWORD")
                .context("export MQTT_PASSWORD for the shared RDN login")?;
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?
                .block_on(async {
                    let mut devices = Vec::new();
                    for (i, url) in urls.into_iter().enumerate() {
                        let id = format!("{prefix}-{i}");
                        let device = timeout(
                            Duration::from_secs(10),
                            Device::connect(url, id, &password, &ca),
                        )
                        .await
                        .context("timed out connecting or subscribing")??;
                        devices.push(device);
                    }
                    let result = probe(&mut devices, offline).await;
                    for device in devices {
                        let _ = device.client.disconnect().await;
                    }
                    result
                })
        }
    }
}

struct Device {
    client: MqttClient,
    topic: String,
    replies: mpsc::Receiver<(Message, Instant)>,
}

impl Device {
    async fn connect(
        mut url: Url,
        id: String,
        password: &str,
        ca: &std::path::Path,
    ) -> Result<Self> {
        let topic = format!("test/{id}");
        let options = ConnectOptions::new(id)
            .with_protocol_version(ProtocolVersion::V311)
            .with_credentials("alleycat", password)
            .with_automatic_reconnect(false);
        let client = MqttClient::with_options(options);
        match url.scheme() {
            "mqtts" => {
                let pem = fs::read(ca).with_context(|| format!("reading {}", ca.display()))?;
                client.set_tls_config(None, None, Some(pem)).await?;
            }
            "wss" => {}
            "ws" if url.host_str() == Some("127.0.0.1") => {}
            _ => bail!("use mqtts:// or wss:// outside the loopback test"),
        }
        if matches!(url.scheme(), "ws" | "wss") && url.path() == "/" {
            url.set_path("/mqtt");
        }
        client.connect(url.as_str()).await?;
        let (tx, replies) = mpsc::channel(16);
        client
            .subscribe(format!("{topic}/pong"), move |msg| {
                let _ = tx.try_send((msg, Instant::now()));
            })
            .await?;
        Ok(Self {
            client,
            topic,
            replies,
        })
    }
}

async fn probe(devices: &mut [Device], offline: bool) -> Result<()> {
    for _ in 0..10 {
        // Send all pings before waiting so concurrent replies exercise routing.
        let mut pending = Vec::new();
        for device in devices.iter_mut() {
            let mut bytes = vec![0, 255];
            bytes.extend_from_slice(Uuid::new_v4().as_bytes());
            let start = Instant::now();
            device
                .client
                .publish(format!("{}/ping", device.topic), bytes.clone())
                .await?;
            if offline {
                // The broker must reject an RDN pretending to be the server.
                device
                    .client
                    .publish(format!("{}/pong", device.topic), b"forged")
                    .await?;
            }
            pending.push((device, bytes, start));
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut complete = true;
        for (device, bytes, start) in pending {
            let Ok(reply) = timeout_at(deadline, device.replies.recv()).await else {
                ensure!(
                    device.client.is_connected().await,
                    "{} disconnected",
                    device.topic
                );
                complete = false;
                continue;
            };
            let (msg, end) = reply.context("MQTT subscription closed")?;
            ensure!(
                !offline
                    && !msg.retain
                    && msg.topic == format!("{}/pong", device.topic)
                    && msg.payload == bytes,
                "unexpected reply on {}",
                msg.topic
            );
            println!(
                "{} {:.2} ms",
                device.topic,
                (end - start).as_secs_f64() * 1000.0
            );
        }
        if offline || complete {
            return Ok(());
        }
    }
    bail!("timed out waiting for matching MQTT replies")
}
