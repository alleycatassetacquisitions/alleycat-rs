use crate::configuration::MqttSettings;
use mqtt5::{ConnectOptions, ConnectionEvent, MqttClient, RetainHandling, SubscribeOptions};
use std::{sync::Arc, time::Duration};
use tokio::sync::{Notify, mpsc};

pub(crate) struct Server {
    url: String,
    options: ConnectOptions,
    active: Option<MqttClient>,
}

impl Server {
    pub(crate) fn build(settings: MqttSettings) -> std::io::Result<Self> {
        let password = std::fs::read_to_string(&settings.password_file).map_err(|error| {
            std::io::Error::new(
                error.kind(),
                format!(
                    "Cannot read MQTT password file {}: {error}",
                    settings.password_file.display()
                ),
            )
        })?;
        let password = password.trim_end_matches(['\r', '\n']);
        if settings.url.trim().is_empty() || password.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "MQTT URL and password must be nonempty",
            ));
        }
        let options = ConnectOptions::new("alleycat-server")
            .with_credentials("backend", password)
            .with_automatic_reconnect(false);
        Ok(Self {
            url: settings.url,
            options,
            active: None,
        })
    }

    pub(crate) async fn run(&mut self) -> ! {
        loop {
            // Start each session with a fresh subscription and no pending replies.
            let client = self
                .active
                .insert(MqttClient::with_options(self.options.clone()));
            if let Err(error) = session(&self.url, client).await {
                tracing::warn!(%error, "MQTT unavailable");
            }
            self.disconnect().await;
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    }

    pub(crate) async fn disconnect(&mut self) {
        if let Some(client) = self.active.take() {
            let _ = client.disconnect().await;
        }
    }
}

async fn session(address: &str, client: &MqttClient) -> mqtt5::Result<()> {
    let disconnected = Arc::new(Notify::new());
    let signal = disconnected.clone();
    client
        .on_connection_event(move |event| {
            if matches!(event, ConnectionEvent::Disconnected { .. }) {
                signal.notify_one();
            }
        })
        .await?;
    client.connect(address).await?;

    // The callback runs on the MQTT reader. Never block it on a slow writer.
    let (tx, mut rx) = mpsc::channel(32);
    let subscription = SubscribeOptions {
        retain_handling: RetainHandling::DontSend,
        retain_as_published: true,
        ..Default::default()
    };
    client
        .subscribe_with_options("test/+/ping", subscription, move |msg| {
            if let Some(reply) = echo(msg) {
                let _ = tx.try_send(reply);
            }
        })
        .await?;
    tracing::info!("MQTT echo subscribed");
    loop {
        tokio::select! {
            _ = disconnected.notified() => break,
            Some((topic, payload)) = rx.recv() => {
                if let Err(error) = client.publish(topic, payload).await {
                    tracing::warn!(%error, "MQTT echo publish failed");
                }
            }
        }
    }
    tracing::warn!("MQTT echo disconnected");
    Ok(())
}

fn echo(msg: mqtt5::Message) -> Option<(String, Vec<u8>)> {
    if msg.retain {
        return None;
    }
    let topic = msg.topic;
    let id = topic.strip_prefix("test/")?.strip_suffix("/ping")?;
    (!id.is_empty() && !id.contains(['/', '+', '#']))
        .then(|| (format!("test/{id}/pong"), msg.payload))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ping(topic: &str) -> mqtt5::Message {
        mqtt5::Message {
            topic: topic.into(),
            payload: vec![0, 255, 42],
            qos: mqtt5::QoS::AtMostOnce,
            retain: false,
            properties: Default::default(),
            stream_id: None,
        }
    }

    #[test]
    fn echoes_binary_and_empty_probes_without_reencoding() {
        let mut msg = ping("test/rdn-02/ping");
        for bytes in [vec![0, 255, 42], vec![]] {
            msg.payload = bytes.clone();
            assert_eq!(echo(msg.clone()), Some(("test/rdn-02/pong".into(), bytes)));
        }
    }

    #[test]
    fn ignores_retained_or_misrouted_probes() {
        let mut stale = ping("test/rdn-02/ping");
        stale.retain = true;
        assert_eq!(echo(stale), None);
        for topic in [
            "test//ping",
            "test/a/b/ping",
            "test/a/pong",
            "test/+/ping",
            "other/a/ping",
        ] {
            assert_eq!(echo(ping(topic)), None);
        }
    }
}
