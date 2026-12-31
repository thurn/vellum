//! What a card noted: the mana of its last activation, the results of dice stored on a
//! permanent, or what it reads from its player's draft.

use vellum_card::{Ability, DraftNotes, Drafting, ManaColor, Subtype};
use vellum_engine::{GameTable, Layout, Observation, Zone};

/// The mana that a permanent noted as its last activation cost was paid, a symbol for each mana
/// as "{U}{U}", as Ice Cauldron does ("note the type and amount of mana spent to pay this
/// activation cost"). `None` for a permanent with no such note.
fn mana<L: Layout>(obs: Observation<'_, L>, slot: L::Slot) -> Option<String> {
    let mut noted = String::new();
    for (color, symbol) in
        (ManaColor::ALL.into_iter()).zip(super::super::rules_text::mana_symbols(u8::MAX))
    {
        for _ in 0..obs.shown().noted_mana_of(slot, color) {
            noted.push_str(symbol);
        }
    }
    (!noted.is_empty()).then_some(noted)
}

/// The results of dice stored on the card in `slot` or the mana it noted ([`mana`]), or else what
/// it reads of the notes made as its player drafted, one value to a line:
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
    if object.zone() == Zone::Battlefield
        && let Some(stored) = stored(&obs.shown().stored_dice(slot))
    {
        return Some(stored);
    }
    if object.zone() == Zone::Battlefield
        && let Some(noted) = mana(obs, slot)
    {
        return Some(noted);
    }
    let name = super::name(t, obs, slot)?;
    let face = obs.shown().definition(slot).face(t);
    let mut read = face.abilities.iter().filter_map(Ability::drafting_line);
    read.find_map(|line| values(*line, t.draft_notes(obs.controller(slot), name)))
}

/// The results stored on a permanent, by place: "5, 3, 3, 1, 1", each with the kind of its die where
/// there are several kinds, "d20 11, d6 3". Every player sees them, since storing a result means "to
/// note both the kind of die rolled and the result of that roll" (see [CR 706.8a]).
///
/// [CR 706.8a]: https://yawgatog.com/resources/magic-rules/#R7068a
fn stored(dice: &[(u8, i64)]) -> Option<String> {
    let &(kind, _) = dice.first()?;
    let one_kind = dice.iter().all(|&(sides, _)| sides == kind);
    let values: Vec<_> = dice
        .iter()
        .map(|(sides, value)| {
            if one_kind {
                value.to_string()
            } else {
                format!("d{sides} {value}")
            }
        })
        .collect();
    Some(values.join(", "))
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
