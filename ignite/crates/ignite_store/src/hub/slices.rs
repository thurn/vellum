//! A claim owns one tree. Its companions remain assigned until the gate
//! lands all their commits or a clean release surrenders the whole claim.

use crate::{Result, StoreError};
use ignite_core::dispatch::SliceMember;
use rusqlite::{Connection, OptionalExtension};

/// The leading ticket of the bundle that `member` joined as a companion.
pub fn leader_of(conn: &Connection, member: &str) -> Result<Option<String>> {
    if !conn.table_exists(None, "dispatch_slices")? {
        return Ok(None);
    }
    Ok(conn
        .query_row(
            "SELECT leader FROM dispatch_slices WHERE member=?1 AND leader!=member",
            [member],
            |r| r.get(0),
        )
        .optional()?)
}

pub fn members(conn: &Connection, leader: &str) -> Result<Vec<SliceMember>> {
    if !conn.table_exists(None, "dispatch_slices")? {
        return Ok(Vec::new());
    }
    let mut select = conn.prepare_cached(
        "SELECT member, files FROM dispatch_slices WHERE leader=?1 ORDER BY position",
    )?;
    let mut rows = select.query([leader])?;
    let mut selected = Vec::new();
    while let Some(row) = rows.next()? {
        let name: String = row.get(0)?;
        let files: String = row.get(1)?;
        selected.push(SliceMember {
            ticket: name
                .parse()
                .map_err(|e: ignite_core::ids::IdError| StoreError::Invalid(e.to_string()))?,
            files: serde_json::from_str(&files).map_err(|e| StoreError::Invalid(e.to_string()))?,
        });
    }
    Ok(selected)
}
