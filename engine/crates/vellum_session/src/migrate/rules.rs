//! Version 24 can state a format's rules in full.

use serde_json::Value;
use vellum_engine::CardTable;

use super::{SessionError, set_version};

/// An older file always names its rules, and version 24 reads the same names, so only the
/// version changes.
pub(super) fn v23_to_v24(mut file: Value, _: &'static CardTable) -> Result<Value, SessionError> {
    set_version(&mut file, 24)?;
    Ok(file)
}
