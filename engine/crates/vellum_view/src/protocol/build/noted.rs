//! The notes a card reads from its player's draft.

use vellum_card::{Ability, DraftNotes, Drafting, Subtype};
use vellum_engine::{GameTable, Layout, Observation, Zone};

/// What the card in `slot` reads of the notes made as its player drafted, one value to a line:
/// the notes for cards with its name of whoever controls it now, so they change with its
/// controller. None for a card the
/// viewer doesn't know, one that reads no notes, and a player with no name or type noted. A
/// player with no number noted has noted 0.
///
/// CR 905.2b: "Any player can look at this information at any time during the draft or game."
/// (see [CR 905.2b](https://yawgatog.com/resources/magic-rules/#R9052b))
pub(super) fn of<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<String> {
    let object = obs.object(slot);
    let shown = matches!(object.zone(), Zone::Battlefield | Zone::Hand | Zone::Stack);
    if !shown || object.face().is_face_down() || obs.card(slot).is_none() {
        return None;
    }
    let name = super::name(t, obs, slot)?;
    let face = obs.shown().definition(slot).face(t);
    let mut read = face.abilities.iter().filter_map(Ability::drafting_line);
    read.find_map(|line| values(*line, t.draft_notes(obs.controller(slot), name)))
}

/// The values of `notes` that a card with the drafting line `line` reads, one to a line.
fn values(line: Drafting, notes: &DraftNotes) -> Option<String> {
    let values = match line {
        Drafting::RevealAndNotePickNumber => return Some(notes.highest.to_string()),
        Drafting::RevealAndNoteNextName | Drafting::NoteCreatureName | Drafting::NoteCardName => {
            notes.names.join("\n")
        }
        Drafting::NoteCreatureTypes => {
            let types: Vec<_> = notes
                .creature_types
                .iter()
                .copied()
                .map(Subtype::name)
                .collect();
            types.join("\n")
        }
        Drafting::RemoveDraftedFaceUp => notes.removed_face_up.join("\n"),
        _ => return None,
    };
    (!values.is_empty()).then_some(values)
}
