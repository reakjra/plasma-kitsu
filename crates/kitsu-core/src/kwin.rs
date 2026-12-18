use anyhow::Result;
use zbus::blocking::Connection;

pub fn active_output() -> Result<String> {
    let reply = Connection::session()?.call_method(
        Some("org.kde.KWin"),
        "/KWin",
        Some("org.kde.KWin"),
        "activeOutputName",
        &(),
    )?;
    Ok(reply.body().deserialize()?)
}
