//! The migration to version 21, from which a shortcut's run records its proposal: the
//! proposer's picks and opponent, and each other player's answer.

use serde_json::{Value, json};
use vellum_engine::CardTable;

use super::set_version;
use crate::SessionError;

/// Version 20 to 21: a run of a version 20 file let every other player decide for
/// themselves in its first iteration, with the default of each option and the first opponent
/// the engine offered. Each run's entry gains the answers that play the same way: every other
/// seat responding at iteration 1.
pub(super) fn v20_to_v21(mut file: Value, _: &'static CardTable) -> Result<Value, SessionError> {
    let seats = (file.get("decks").and_then(Value::as_array)).map_or(2, Vec::len);
    let seats = u64::try_from(seats).unwrap_or(2).max(1);
    if let Some(log) = file.get_mut("log").and_then(Value::as_array_mut) {
        for entry in log {
            let Some(run) = (entry.get_mut("shortcut")).and_then(Value::as_object_mut) else {
                continue;
            };
            if run.contains_key("responses") {
                continue;
            }
            let proposer = run.get("seat").and_then(Value::as_u64).unwrap_or(0);
            let responses: Vec<Value> = (1..seats)
                .map(|k| (proposer + k) % seats)
                .map(|seat| json!({ "seat": seat, "response": { "respondAt": 1 } }))
                .collect();
            run.insert("responses".to_owned(), Value::Array(responses));
        }
    }
    set_version(&mut file, 21)?;
    Ok(file)
}
