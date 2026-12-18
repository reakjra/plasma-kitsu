use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use ureq::Agent;

const TIMEOUT: Duration = Duration::from_secs(30);
const RESPONSE_LIMIT: u64 = 64 * 1024 * 1024;

pub fn post_json<T: DeserializeOwned>(
    service: &str,
    url: &str,
    (header, secret): (&str, &str),
    body: &impl Serialize,
) -> Result<T> {
    let agent = Agent::new_with_config(
        Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .http_status_as_error(false)
            .build(),
    );
    let mut response = agent
        .post(url)
        .header(header, secret)
        .send_json(body)
        .with_context(|| format!("cannot reach {service}"))?;

    let status = response.status();
    let reader = response.body_mut().with_config().limit(RESPONSE_LIMIT);
    if !status.is_success() {
        let reply: Value = reader.read_json().unwrap_or_default();
        let reason = failure_reason(&reply)
            .unwrap_or_else(|| status.canonical_reason().unwrap_or("unknown error").into());
        bail!("{service} answered {}: {reason}", status.as_u16());
    }
    reader
        .read_json()
        .with_context(|| format!("{service} sent an unexpected reply"))
}

fn failure_reason(reply: &Value) -> Option<String> {
    let message = reply
        .pointer("/error/message")
        .or(reply.get("message"))?
        .as_str()?;
    let details = reply.pointer("/error/details").and_then(Value::as_array);
    let hints: Vec<_> = details
        .into_iter()
        .flatten()
        .flat_map(|detail| [detail.get("reason"), detail.pointer("/metadata/consumer")])
        .filter_map(|hint| hint?.as_str())
        .collect();
    Some(if hints.is_empty() {
        message.into()
    } else {
        format!("{message} ({})", hints.join(", "))
    })
}
