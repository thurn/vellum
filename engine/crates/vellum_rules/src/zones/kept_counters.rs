//! Objects whose counters stay on them as they change zones.
//!
//! Implements: none. Reads which counters go with an object that moves.

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};
use crate::zone::Place;

/// Whether the counters on the object in `slot` stay on it if it moves to `to` now
/// ([`vellum_card::Ability::retain_counters_except`]). It must have the ability in the zone it is
/// in: one that lost its abilities there keeps no counters. An object that ceases to exist
/// takes none with it. One test in a game with no such ability.
#[inline]
fn stay<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, to: Zone) -> bool {
    t.can(Capability::KeepsCounters) && has_ability(s, t, slot, to)
}

#[cold]
#[inline(never)]
fn has_ability<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, to: Zone) -> bool {
    to != Zone::Nowhere
        && s.counters(slot).any()
        && s.abilities(t, slot).any(|(_, ability)| {
            (ability.loses_counters_in()).is_some_and(|zones| !zones.contains(to))
        })
}

/// The objects of `moves`, each with where it goes, whose counters stay on them ([`stay`]). Read
/// before any of them moves, since one that leaves first may be what gives or takes an ability.
#[inline]
pub(crate) fn keepers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    moves: impl Iterator<Item = (L::Slot, Zone)>,
) -> Bitboard<L::Slot> {
    if !t.can(Capability::KeepsCounters) {
        return Bitboard::EMPTY;
    }
    moves
        .filter(|&(slot, to)| has_ability(s, t, slot, to))
        .map(|(slot, _)| slot)
        .collect()
}

/// Moves the object in `slot`, with its counters if they stay on it.
#[inline]
pub(crate) fn move_object<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    to: Zone,
    place: Place,
) -> Result<(), Full> {
    if stay(s, t, slot, to) {
        s.move_object_with_counters(sink, slot, to, place)
    } else {
        s.move_object(sink, slot, to, place)
    }
}
