//! Replay edits to one original scenario for `just oracle-shrink`. The edits use the
//! original script and setup indices, before the oracle dump adds its checkpoints.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::{self, ErrorKind};
use std::panic::catch_unwind;

use vellum_engine::CardTable;

use crate::{Scenario, dump_entry, setup_source, source};

/// Each line gives the action prefix length (null for all actions), then the indices to
/// omit from battlefield, hand and graveyard. Each zone is in seat order, with the shared
/// graveyard last. The reply at the same line index contains the replay and its source.
pub fn write_edits(
    table: &'static CardTable,
    wanted: &[(&str, &Scenario)],
    edits: &[String],
    checkpoints: bool,
    mut write: impl FnMut(&str) -> io::Result<()>,
) -> io::Result<()> {
    let [(card, original)] = wanted else {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            format!("--shrink needs one scenario, found {}", wanted.len()),
        ));
    };
    for edit in edits {
        let edit: Edit = serde_json::from_str(edit).map_err(io::Error::other)?;
        let scenario = apply(edit, original)?;
        // A candidate can remove a card the original setup assumes is present. A
        // panic during its replay makes that candidate unusable, like a rejected script.
        let entry = catch_unwind(|| dump_entry(table, card, &scenario, checkpoints))
            .unwrap_or_else(|panic| {
                let message = panic
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| panic.downcast_ref::<&str>().copied())
                    .unwrap_or("Vellum panicked");
                serde_json::json!({"crash": message}).to_string()
            });
        let count = scenario.actions.len();
        let source =
            serde_json::to_string(&scenario_source(&scenario)).map_err(io::Error::other)?;
        write(&format!(
            r#"{{"entry":{entry},"action_count":{count},"source":{source}}}"#
        ))?;
    }
    Ok(())
}

type Edit = (Option<usize>, Omitted, Omitted, Omitted);
type Omitted = BTreeSet<usize>;

fn apply(edit: Edit, original: &Scenario) -> io::Result<Scenario> {
    let (actions, mut battlefield, mut hand, mut graveyard) = edit;
    let mut scenario = *original;
    scenario.actions = original
        .actions
        .get(..actions.unwrap_or(original.actions.len()))
        .ok_or_else(bad_index)?;
    let mut board_at = 0;
    let mut hand_at = 0;
    let mut grave_at = 0;
    for player in &mut scenario.setup.players[..usize::from(scenario.setup.seats)] {
        player.battlefield = omit(player.battlefield, &mut battlefield, &mut board_at);
        player.permanents = omit(player.permanents, &mut battlefield, &mut board_at);
        player.hand = omit(player.hand, &mut hand, &mut hand_at);
        player.graveyard = omit(player.graveyard, &mut graveyard, &mut grave_at);
    }
    if let Some(shared) = &mut scenario.setup.shared {
        shared.graveyard = omit(shared.graveyard, &mut graveyard, &mut grave_at);
    }
    if !battlefield.is_empty() || !hand.is_empty() || !graveyard.is_empty() {
        return Err(bad_index());
    }
    Ok(scenario)
}

fn bad_index() -> io::Error {
    io::Error::new(
        ErrorKind::InvalidInput,
        "--shrink edit is outside the original scenario",
    )
}

fn omit<T: Copy>(items: &'static [T], omitted: &mut Omitted, offset: &mut usize) -> &'static [T] {
    let first = *offset;
    *offset += items.len();
    if omitted.range(first..*offset).next().is_none() {
        return items;
    }
    items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| (!omitted.remove(&(first + index))).then_some(*item))
        .collect::<Vec<_>>()
        .leak()
}

fn scenario_source(scenario: &Scenario) -> String {
    let mut text = setup_source(scenario);
    if !scenario.interaction.is_empty() {
        let _ = writeln!(text, "    .interaction(&{:?})", scenario.interaction);
    }
    if !scenario.actions.is_empty() {
        text.push_str("    .actions(&[\n");
        for action in scenario.actions {
            let _ = writeln!(text, "        {},", source(action));
        }
        text.push_str("    ])\n");
    }
    text
}
