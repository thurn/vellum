//! Moves into and out of the library and the graveyard that both players share in a game with
//! one deck.
//!
//! Implements: none. The rules that move a card belong to the rules crate.

use crate::fixed::Full;
use crate::layout::{Layout, Piles, Table};
use crate::players::seated_entries;
use crate::state::{State, Zone};
use crate::zone::Place;

use super::place::place_in_shared_library;

/// Takes a card out of the shared library or graveyard, `zone`, and out of both players' sets
/// of it.
#[cold]
#[inline(never)]
pub(super) fn leave_shared<L: Layout>(s: &mut State<L>, slot: L::Slot, zone: Zone) {
    if zone == Zone::Library {
        s.zones.library.remove_item(0, slot);
        s.flags.derived_dirty |= s.layers_read_libraries();
    } else {
        s.zones.graveyard.remove_item(0, slot);
        s.flags.derived_dirty |= s.layers_read_graveyards();
    }
    for members in s.zones.members.as_mut_slice() {
        members[zone.index()].remove(slot);
    }
}

/// Puts a card into the shared library, at `place`, or on top of the shared graveyard, `to`,
/// and into both players' sets of it.
#[cold]
#[inline(never)]
pub(super) fn enter_shared<L: Layout>(
    s: &mut State<L>,
    slot: L::Slot,
    to: Zone,
    place: Place,
) -> Result<(), Full> {
    if to == Zone::Library {
        place_in_shared_library(&mut s.zones.library, slot, place)?;
        s.flags.derived_dirty |= s.layers_read_libraries();
    } else {
        s.zones.graveyard.push_shared(slot)?;
        s.flags.derived_dirty |= s.layers_read_graveyards();
    }
    for members in seated_entries(s.seated(), &mut s.zones.members) {
        members[to.index()].insert(slot);
    }
    Ok(())
}
