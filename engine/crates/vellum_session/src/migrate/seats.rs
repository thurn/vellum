//! The migrations to version 17, from which a game seats as many players as it has decks, to
//! version 18, which adds the entry of a shortcut's run, and to version 20, which names
//! every human seat and the seat of each human's own entry.

use serde_json::{Value, json};
use vellum_engine::CardTable;

use super::set_version;
use crate::SessionError;

/// Version 16 to 17: from version 17 a game seats as many players as it has decks, and
/// names an agent for each seat the human does not play. A file before it was a game of two:
/// its `opponent`, the agent in the seat that was not `human`'s, becomes that seat's entry of
/// `agents`, and its `sharedDeck` becomes the `format`.
pub(super) fn v16_to_v17(mut file: Value, _: &'static CardTable) -> Result<Value, SessionError> {
    seats_to_lists(&mut file);
    set_version(&mut file, 17)?;
    Ok(file)
}

/// Version 17 to 18: version 18 adds an entry for a shortcut's run
/// ([`crate::replay::Entry::Shortcut`]), which no older file has, so a version 17 file reads
/// unchanged.
pub(super) fn v17_to_v18(mut file: Value, _: &'static CardTable) -> Result<Value, SessionError> {
    set_version(&mut file, 18)?;
    Ok(file)
}

/// Version 18 to 19: version 19 adds direct state edits, agent reseeds, chance resets
/// ([`crate::replay::Entry::Edit`], [`crate::replay::Entry::Reseed`],
/// [`crate::replay::Entry::ChanceReset`]), and [`crate::replay::ReplayFile::edited`], none of
/// which an older file has, so a version 18 file reads unchanged.
pub(super) fn v18_to_v19(mut file: Value, _: &'static CardTable) -> Result<Value, SessionError> {
    set_version(&mut file, 19)?;
    Ok(file)
}

/// Version 19 to 20: version 20 seats several humans. The file's `human`, one seat or none,
/// becomes the list `humans`, and each entry a human makes of their own accord (a change of
/// stops, a concession, an undo, a pass on and a shortcut's run) names that human's seat. A file
/// before it had one human at most, whose seat each such entry takes.
pub(super) fn v19_to_v20(mut file: Value, _: &'static CardTable) -> Result<Value, SessionError> {
    humans_to_list(&mut file);
    set_version(&mut file, 20)?;
    Ok(file)
}

/// Rewrites `file`'s one human seat and its own entries as version 20 names them
/// ([`v19_to_v20`]). A file a re-recording step wrote names them already, and a field or
/// entry in that form is left as it is.
pub(super) fn humans_to_list(file: &mut Value) {
    let Some(fields) = file.as_object_mut() else {
        return;
    };
    if let Some(human) = fields.remove("human") {
        let humans = if human.is_null() {
            Vec::new()
        } else {
            vec![human]
        };
        fields
            .entry("humans")
            .or_insert_with(|| Value::Array(humans));
    }
    let seat = (fields.get("humans").and_then(Value::as_array))
        .and_then(|humans| humans.first())
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let Some(log) = fields.get_mut("log").and_then(Value::as_array_mut) else {
        return;
    };
    for entry in log {
        // A unit entry, written as its name alone.
        if let Some(name @ ("concede" | "undo" | "passOn")) = entry.as_str() {
            *entry = json!({ name: { "seat": seat } });
            continue;
        }
        let Some(entry) = entry.as_object_mut() else {
            continue;
        };
        if let Some(stops) = entry.get_mut("stops")
            && stops.get("seat").is_none()
        {
            *stops = json!({ "seat": seat, "stops": stops.take() });
        }
        if let Some(Value::Object(shortcut)) = entry.get_mut("shortcut") {
            shortcut.entry("seat").or_insert_with(|| seat.into());
        }
    }
}

/// Rewrites the two-seat fields of `file`, a file before version 17, as version 17 names them
/// ([`v16_to_v17`]). A file that has them already, as one a re-recording step wrote does, is
/// left as it is.
pub(super) fn seats_to_lists(file: &mut Value) {
    let Some(fields) = file.as_object_mut() else {
        return;
    };
    if fields.contains_key("agents") {
        return;
    }
    let shared = fields.remove("sharedDeck").and_then(|v| v.as_bool()) == Some(true);
    let format = if shared { "sharedDeck" } else { "constructed" };
    fields.insert("format".to_owned(), format.into());
    let human = fields.get("human").and_then(Value::as_u64).unwrap_or(0);
    let opponent = fields.remove("opponent").unwrap_or_else(|| "".into());
    // A game of two: the agent sat in the seat that was not the human's.
    let agents = if opponent.as_str().is_some_and(str::is_empty) {
        Vec::new()
    } else {
        vec![Value::Array(vec![(1 - human.min(1)).into(), opponent])]
    };
    fields.insert("agents".to_owned(), Value::Array(agents));
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::to_current;
    use super::*;

    /// The migrations under test never read a card, so the table has none.
    static CARDS: CardTable = CardTable::new(&[]);

    /// A version 16 file, a game of two, names the agent of the seat across from the human and
    /// its format once migrated, and loads as this build's format.
    #[test]
    fn version_16_to_17_names_each_seats_agent() {
        let v16 = |human: u8, shared: bool| {
            let mut file = json!({ "formatVersion": 16, "seed": 5,
                "decks": [[[60, "Island"]], [[60, "Island"]]], "human": human,
                "opponent": "greedy",
                "stops": { "fullControl": false, "yours": [], "theirs": [] }, "log": [] });
            if shared {
                file["sharedDeck"] = true.into();
            }
            file
        };
        let v17 = v16_to_v17(v16(1, true), &CARDS).unwrap();
        assert_eq!(v17["formatVersion"], 17);
        assert_eq!(v17["agents"], json!([[0, "greedy"]]));
        assert_eq!(v17["format"], "sharedDeck");
        assert!(v17.get("opponent").is_none() && v17.get("sharedDeck").is_none());
        let file = to_current(v16(0, false), &CARDS).unwrap();
        assert_eq!(file.agents, [(1, "greedy".to_owned())]);
        assert_eq!(file.humans, [0]);
        assert_eq!(file.format, vellum_engine::Format::CONSTRUCTED);
        assert_eq!(file.decks.len(), 2);
    }

    /// A version 18 file (the previous format, without `edited` or edit entries) migrates to
    /// version 19 with `edited == false` and loads cleanly.
    #[test]
    fn version_18_to_19_loads_previous_format() {
        let v18 = json!({
            "formatVersion": 18,
            "seed": 7,
            "format": "constructed",
            "decks": [[[60, "Island"]], [[60, "Island"]]],
            "human": 0,
            "agents": [[1, "random"]],
            "stops": { "fullControl": false, "yours": [], "theirs": [] },
            "log": []
        });
        let migrated = v18_to_v19(v18.clone(), &CARDS).unwrap();
        assert_eq!(migrated["formatVersion"], 19);
        let file = to_current(v18, &CARDS).unwrap();
        assert_eq!(file.format_version, crate::replay::FORMAT_VERSION);
        assert!(!file.edited);
        assert_eq!(file.seed, 7);
    }

    /// A version 19 file names its one human as `human`, and its stops, concession, undo,
    /// pass on and shortcut entries name no seat. Version 20 lists the human seats and names the
    /// human's seat in each of those entries, and a file already in that form, as a
    /// re-recording step writes it, is left as it is.
    #[test]
    fn version_19_to_20_names_each_humans_seat() {
        let stops = json!({ "fullControl": true, "yours": [], "theirs": [] });
        let shortcut = json!({ "card": "Aluren", "pieces": [], "ran": 2 });
        let v19 = json!({
            "formatVersion": 19,
            "seed": 7,
            "format": "constructed",
            "decks": [[[60, "Island"]], [[60, "Island"]]],
            "human": 1,
            "agents": [[0, "random"]],
            "stops": stops,
            "log": ["passOn", { "stops": stops }, "undo", { "shortcut": shortcut }, "halt", "concede"]
        });
        let v20 = v19_to_v20(v19.clone(), &CARDS).unwrap();
        assert_eq!(v20["formatVersion"], 20);
        assert_eq!(v20["humans"], json!([1]));
        assert!(v20.get("human").is_none());
        assert_eq!(
            v20["log"],
            json!([
                { "passOn": { "seat": 1 } },
                { "stops": { "seat": 1, "stops": stops } },
                { "undo": { "seat": 1 } },
                { "shortcut": { "seat": 1, "card": "Aluren", "pieces": [], "ran": 2 } },
                "halt",
                { "concede": { "seat": 1 } },
            ])
        );
        let mut again = v20.clone();
        again["formatVersion"] = 19.into();
        let mut twice = v19_to_v20(again, &CARDS).unwrap();
        twice["formatVersion"] = 20.into();
        assert_eq!(twice, v20, "a file in version 20's form is left as it is");
        let file = to_current(v19, &CARDS).unwrap();
        assert_eq!(file.humans, [1]);

        let no_human = json!({ "formatVersion": 19, "human": null, "log": [] });
        assert_eq!(v19_to_v20(no_human, &CARDS).unwrap()["humans"], json!([]));
    }
}
