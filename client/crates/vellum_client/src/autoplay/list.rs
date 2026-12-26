//! The first decision the viewer faces in each card spec moment, which the `client-completion`
//! check family groups its checks by (`vellum --completion-list`).

use std::fmt;

use serde::Deserialize;
use serde::de::{IgnoredAny, MapAccess, Visitor};
use vellum_inspect::{recordings, stress};
use vellum_protocol::ipc::GAME_UPDATE;
use vellum_protocol::prompt::shape_name;
use vellum_protocol::protocol::Status;
use vellum_protocol::{GameUpdate, Seat};

type DecisionSummary = (&'static str, &'static str, usize);

/// Prints one JSON line for each card spec moment and seat whose recording shows the viewer a
/// decision: `name`, `seat` (0 or 1), `shape`, `purpose` and `candidates`, the first
/// decision's candidate count. A moment whose viewer never decides has no line.
///
/// # Errors
///
/// When the recordings pack cannot be built or read, or a recording cannot be decoded.
pub fn print() -> Result<(), String> {
    let results = recordings::scan_json(
        |name, _| is_card_moment(name),
        |name, seat, json| -> Result<Option<(String, u8, DecisionSummary)>, String> {
            let json = json?;
            let Some(summary) =
                first_decision_in_json(json).map_err(|e| format!("{name}: not messages: {e}"))?
            else {
                return Ok(None);
            };
            Ok(Some((name.to_owned(), u8::from(seat != Seat::P0), summary)))
        },
    )?;

    // Collect every row before printing so any recording error leaves stdout empty.
    let mut rows = Vec::new();
    for result in results {
        if let Some(row) = result? {
            rows.push(row);
        }
    }
    for (name, seat, (shape, purpose, candidates)) in rows {
        println!(
            "{}",
            serde_json::json!({
                "name": name,
                "seat": seat,
                "shape": shape,
                "purpose": purpose,
                "candidates": candidates,
            })
        );
    }
    Ok(())
}

/// A card spec moment is `<card>/<moment>`; fixtures and stress boards have no slash
/// in their names, and the `screen/` aliases name stories, not card moments.
fn is_card_moment(name: &str) -> bool {
    name.contains('/') && !name.starts_with("screen/") && stress::Board::parse(name).is_none()
}

/// Finds the first valid deciding `game-update` in a JSON array of fixture messages without
/// building a DOM for non-`game-update` events or non-deciding views.
fn first_decision_in_json(json: &[u8]) -> Result<Option<DecisionSummary>, String> {
    let mut i = skip_ws(json, 0);
    if json.get(i) != Some(&b'[') {
        return Err("expected a JSON array".to_owned());
    }
    i = skip_ws(json, i + 1);
    if json.get(i) == Some(&b']') {
        return Ok(None);
    }
    loop {
        let start = i;
        let end = scan_json_value(json, start)?;
        if let Some(summary) = check_message(&json[start..end]).map_err(|e| e.to_string())? {
            return Ok(Some(summary));
        }
        i = skip_ws(json, end);
        match json.get(i) {
            Some(b',') => i = skip_ws(json, i + 1),
            Some(b']') => return Ok(None),
            Some(b) => return Err(format!("expected ',' or ']', found byte {b:#x}")),
            None => return Err("unterminated JSON array".to_owned()),
        }
    }
}

fn check_message(bytes: &[u8]) -> Result<Option<DecisionSummary>, serde_json::Error> {
    let maybe: MaybeDeciding = serde_json::from_slice(bytes)?;
    if !maybe.0 {
        return Ok(None);
    }
    // Validate the full `GameUpdate` only for messages whose status is `deciding`.
    let Ok(event) = serde_json::from_slice::<GameUpdateEvent>(bytes) else {
        return Ok(None);
    };
    let Status::Deciding { decision } = event.payload.view.status else {
        return Ok(None);
    };
    Ok(Some((
        shape_name(decision.prompt.shape()),
        decision.prompt.purpose.name(),
        decision.candidates.len(),
    )))
}

#[derive(Deserialize)]
struct GameUpdateEvent {
    payload: GameUpdate,
}

/// True when the JSON message is a `game-update` event whose `view.status.kind` is `"deciding"`.
/// All other fields are skipped with `IgnoredAny` so waiting views allocate nothing.
struct MaybeDeciding(bool);

impl<'de> Deserialize<'de> for MaybeDeciding {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct MsgVisitor;
        impl<'de> Visitor<'de> for MsgVisitor {
            type Value = MaybeDeciding;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a fixture message")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut is_game_update: Option<bool> = None;
                let mut payload_deciding: Option<bool> = None;
                while let Some(key) = map.next_key::<&str>()? {
                    match key {
                        "event" => {
                            let event: &str = map.next_value()?;
                            is_game_update = Some(event == GAME_UPDATE);
                        }
                        "payload" if is_game_update == Some(false) => {
                            map.next_value::<IgnoredAny>()?;
                        }
                        "payload" => {
                            let payload: MaybePayload = map.next_value()?;
                            payload_deciding = Some(payload.0);
                        }
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                Ok(MaybeDeciding(
                    is_game_update == Some(true) && payload_deciding == Some(true),
                ))
            }
        }
        deserializer.deserialize_map(MsgVisitor)
    }
}

struct MaybePayload(bool);

impl<'de> Deserialize<'de> for MaybePayload {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PayloadVisitor;
        impl<'de> Visitor<'de> for PayloadVisitor {
            type Value = MaybePayload;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a game-update payload")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut deciding = false;
                while let Some(key) = map.next_key::<&str>()? {
                    if key == "view" {
                        let view: MaybeView = map.next_value()?;
                        deciding = view.0;
                    } else {
                        map.next_value::<IgnoredAny>()?;
                    }
                }
                Ok(MaybePayload(deciding))
            }
        }
        deserializer.deserialize_map(PayloadVisitor)
    }
}

struct MaybeView(bool);

impl<'de> Deserialize<'de> for MaybeView {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ViewVisitor;
        impl<'de> Visitor<'de> for ViewVisitor {
            type Value = MaybeView;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a player view")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut deciding = false;
                while let Some(key) = map.next_key::<&str>()? {
                    if key == "status" {
                        let status: MaybeStatus = map.next_value()?;
                        deciding = status.0;
                    } else {
                        map.next_value::<IgnoredAny>()?;
                    }
                }
                Ok(MaybeView(deciding))
            }
        }
        deserializer.deserialize_map(ViewVisitor)
    }
}

struct MaybeStatus(bool);

impl<'de> Deserialize<'de> for MaybeStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct StatusVisitor;
        impl<'de> Visitor<'de> for StatusVisitor {
            type Value = MaybeStatus;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a view status")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut deciding = false;
                while let Some(key) = map.next_key::<&str>()? {
                    if key == "kind" {
                        let kind: &str = map.next_value()?;
                        deciding = kind == "deciding";
                    } else {
                        map.next_value::<IgnoredAny>()?;
                    }
                }
                Ok(MaybeStatus(deciding))
            }
        }
        deserializer.deserialize_map(StatusVisitor)
    }
}

fn skip_ws(bytes: &[u8], mut i: usize) -> usize {
    while let Some(&b) = bytes.get(i) {
        if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
            i += 1;
        } else {
            break;
        }
    }
    i
}

/// Returns the end index (exclusive) of one JSON value starting at `start`.
fn scan_json_value(bytes: &[u8], start: usize) -> Result<usize, String> {
    let mut i = start;
    let mut depth = 0usize;
    while let Some(&b) = bytes.get(i) {
        match b {
            b'"' => {
                i += 1;
                while let Some(&c) = bytes.get(i) {
                    i += 1;
                    if c == b'\\' {
                        if i >= bytes.len() {
                            return Err("unterminated string escape".to_owned());
                        }
                        i += 1;
                    } else if c == b'"' {
                        break;
                    }
                }
                if depth == 0 {
                    return Ok(i);
                }
            }
            b'{' | b'[' => {
                depth += 1;
                i += 1;
            }
            b'}' | b']' => {
                if depth == 0 {
                    return Err("unexpected closing delimiter".to_owned());
                }
                depth -= 1;
                i += 1;
                if depth == 0 {
                    return Ok(i);
                }
            }
            b',' if depth == 0 => return Ok(i),
            _ => i += 1,
        }
    }
    if depth == 0 && i > start {
        Ok(i)
    } else {
        Err("unterminated JSON value".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maybe_deciding_accepts_payload_before_event() {
        let json = br#"{"payload":{"session":null,"view":{"status":{"kind":"deciding"}}},"event":"game-update"}"#;
        let maybe: MaybeDeciding = serde_json::from_slice(json).unwrap();
        assert!(maybe.0);

        let waiting =
            br#"{"payload":{"view":{"status":{"kind":"thinking"}}},"event":"game-update"}"#;
        let maybe: MaybeDeciding = serde_json::from_slice(waiting).unwrap();
        assert!(!maybe.0);

        let other = br#"{"payload":{"view":{"status":{"kind":"deciding"}}},"event":"log"}"#;
        let maybe: MaybeDeciding = serde_json::from_slice(other).unwrap();
        assert!(!maybe.0);
    }
}
