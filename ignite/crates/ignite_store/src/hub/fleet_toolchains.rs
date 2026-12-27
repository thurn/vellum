//! The compiler releases each machine last reported, as JSON in its `machines` row.

use ignite_core::toolchain::Installed;
use rusqlite::{Connection, params};

use crate::{Result, StoreError};

/// Keeps what `machine` reported; a heartbeat without a list leaves the one it has. A heartbeat
/// every few seconds repeats the same list, so only a changed one is written.
pub(super) fn record(
    conn: &Connection,
    machine: &str,
    installed: Option<&[Installed]>,
) -> Result<()> {
    let Some(installed) = installed else {
        return Ok(());
    };
    let text = serde_json::to_string(installed).map_err(|e| StoreError::Invalid(e.to_string()))?;
    conn.execute(
        "UPDATE machines SET toolchains = ?2 WHERE id = ?1 AND toolchains IS NOT ?2",
        params![machine, text],
    )?;
    Ok(())
}

/// The list kept in a `machines` row; `None` before the first report, and for a list this hub
/// cannot read.
pub fn parse(text: Option<&str>) -> Option<Vec<Installed>> {
    serde_json::from_str(text?).ok()
}
