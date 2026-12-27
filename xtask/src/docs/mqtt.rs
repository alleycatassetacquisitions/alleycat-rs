use crate::project::project_root;
use anyhow::{Context, Result};
use serde_json::Value;
use std::{fmt::Write, fs};

pub(super) fn generate(check: bool) -> Result<()> {
    let root = project_root()?;
    let spec = serde_json::from_slice(&fs::read(root.join("docs/mqtt.asyncapi.json"))?)?;
    super::publish("mqtt", "static/mqtt.html", render(&spec)?, check)
}

fn text(object: &Value, field: &str) -> Result<String> {
    let value = object[field]
        .as_str()
        .with_context(|| format!("expected text in {field}"))?;
    Ok(value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;"))
}

fn resolve<'a>(spec: &'a Value, reference: &Value) -> Result<&'a Value> {
    let path = reference["$ref"]
        .as_str()
        .and_then(|s| s.strip_prefix('#'))
        .context("expected a local AsyncAPI reference")?;
    spec.pointer(path)
        .with_context(|| format!("unknown AsyncAPI reference #{path}"))
}

fn render(spec: &Value) -> Result<String> {
    let title = text(&spec["info"], "title")?;
    let mut html = format!(
        r#"<!doctype html>
<html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
body {{ max-width: 44rem; margin: 3rem auto; padding: 0 1rem; font: 1rem/1.6 system-ui; color: #222 }}
h2 {{ margin-top: 2rem; border-bottom: 1px solid #ccc }}
</style>
<a href="/">Alleycat API</a>
<h1>{title}</h1>
<p>{}</p>
<p><b>{{rdn}}</b> — {}</p>
"#,
        text(&spec["info"], "description")?,
        text(&spec["components"]["parameters"]["rdn"], "description")?
    );
    let operations = spec["operations"]
        .as_object()
        .context("missing MQTT operations")?;
    for operation in operations.values() {
        let channel = resolve(spec, &operation["channel"])?;
        let message = resolve(spec, &channel["messages"]["bytes"])?;
        let binding = &operation["bindings"]["mqtt"];
        writeln!(html, "<h2><code>{}</code></h2>", text(channel, "address")?)?;
        writeln!(html, "<p>{}</p>", text(operation, "description")?)?;
        writeln!(
            html,
            "<p>QoS {} · Retain {} · <code>{}</code></p>",
            binding["qos"].as_u64().context("missing MQTT QoS")?,
            binding["retain"].as_bool().context("missing retain flag")?,
            text(message, "contentType")?
        )?;
        writeln!(html, "<p>{}</p>", text(message, "description")?)?;
    }
    writeln!(
        html,
        "<h2>Example</h2>\n<p>{}</p>\n</html>",
        text(spec, "x-example")?
    )?;
    Ok(html)
}
