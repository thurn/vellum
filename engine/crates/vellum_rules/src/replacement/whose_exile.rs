//! Whose spell or ability exiles a permanent that a replacement effect puts into exile, for "a spell or
//! ability you control exiles one or more permanents from the battlefield"
//! ([`vellum_card::TriggerEvent::ExiledFromHandOrByYou`]).
//!
//! Implements: none. Notes what its parent module chose, only in a game that asks.

use super::{Destination, Destinations, Source};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;

/// Notes who controls the effect of `found` that puts the permanent in `slot` into exile, as
/// `instead` says.
///
/// Several effects with that one result are applied together, though its controller chooses one
/// (see CR 616.1). An effect of theirs is the one they would choose, where there is one.
#[cold]
#[inline(never)]
pub(super) fn note<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    found: &Destinations<L::Slot>,
    instead: Destination<L::Slot>,
) {
    let controller = s.controller(slot);
    let mut each = (found.iter().flatten())
        .filter(|(_, destination)| *destination == instead)
        .map(|&(source, _)| controller_of(s, slot, source));
    let first = each.next().flatten();
    let by = if first == Some(controller) || each.any(|by| by == Some(controller)) {
        Some(controller)
    } else {
        first
    };
    sink.exiled_instead_by.push((slot, by));
}

/// Who controls the spell or ability of the effect `source` on the permanent in `slot`. A finality
/// counter exiles it by a rule of the game (see CR 122.1h), and so does the rule about commanders.
fn controller_of<L: Layout>(s: &State<L>, slot: L::Slot, source: Source<L::Slot>) -> Option<Seat> {
    match source {
        Source::Finality | Source::Commander | Source::Astrotorium => None,
        Source::Ability(permanent, _) => Some(s.controller(permanent)),
        Source::Own(_) => Some(s.controller(slot)),
        // One the permanent brought from its spell, as a card cast from its owner's graveyard does,
        // notes nobody: its owner cast it, whoever controls it now.
        Source::Effect(_) => s.exiles_instead_for(slot).or(s.object(slot).owner()),
        Source::Lasting(since) => (s.lasting_replacements())
            .find(|at| at.timestamp == since)
            .map(|at| at.player),
    }
}
