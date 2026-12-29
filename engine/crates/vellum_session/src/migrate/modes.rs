//! Version 23 records the selected mode separately from the kernel rules.

use serde_json::Value;
use vellum_engine::CardTable;
use vellum_protocol::{COMMANDER_FORMAT, CONSTRUCTED_MODE, DANDAN_MODE};

use super::{Msg, SessionError, bad, set_version};
use crate::replay::SavedModule;

pub(super) fn v22_to_v23(mut file: Value, _: &'static CardTable) -> Result<Value, SessionError> {
    set_version(&mut file, 23)?;
    name_mode(&mut file)?;
    Ok(file)
}

/// The first two migrations re-record a game with today's fields. Leave those
/// alone. The assigned decks, seat order and setup results never need rewriting.
pub(super) fn name_mode(file: &mut Value) -> Result<(), SessionError> {
    let Some(fields) = file.as_object_mut() else {
        return Ok(());
    };
    let Some(format) = fields.remove("format") else {
        return Ok(());
    };
    let id = match format.as_str() {
        Some("sharedDeck" | DANDAN_MODE) => DANDAN_MODE,
        Some(COMMANDER_FORMAT) => COMMANDER_FORMAT,
        Some(CONSTRUCTED_MODE) => CONSTRUCTED_MODE,
        _ => {
            return Err(SessionError::BadReplay {
                reason: Msg::error_cause(format!("unknown saved format {format}")),
            });
        }
    };
    for (key, value) in [
        ("rules", Value::from(id)),
        ("modeId", Value::from(id)),
        (
            "modules",
            crate::json::to_value(&SavedModule::for_mode(id)).map_err(|e| bad(&e))?,
        ),
    ] {
        if fields
            .insert(key.to_owned(), value.clone())
            .is_some_and(|old| old != value)
        {
            return Err(SessionError::BadReplay {
                reason: Msg::error_cause(format!("saved {key} conflicts with {format}")),
            });
        }
    }
    Ok(())
}
