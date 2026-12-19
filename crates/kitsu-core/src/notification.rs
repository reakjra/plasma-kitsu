use std::collections::HashMap;

use anyhow::Result;
use zbus::blocking::Connection;
use zbus::zvariant::Value;

use crate::APP_ID;

const APP_TITLE: &str = "Kitsu";
const SERVER_TIMEOUT: i32 = -1;

pub fn send(summary: &str, body: &str) -> Result<()> {
    let actions: &[&str] = &[];
    let hints = HashMap::from([("desktop-entry", Value::from(APP_ID))]);
    Connection::session()?.call_method(
        Some("org.freedesktop.Notifications"),
        "/org/freedesktop/Notifications",
        Some("org.freedesktop.Notifications"),
        "Notify",
        &(
            APP_TITLE,
            0u32,
            APP_ID,
            summary,
            body,
            actions,
            hints,
            SERVER_TIMEOUT,
        ),
    )?;
    Ok(())
}
