//! What a permanent remembers of where it came from as it enters the battlefield: that its
//! spell was cast, the zone it was cast from, and the zone it was put onto the battlefield from.
//!
//! Implements: none. Coordinates with its parent module, which declares the move's rules.

use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{Memo, State, Zone};
use crate::table::{Capability, GameTable};

/// The zone the spell in `slot` was cast from, if the object moves from the stack in a game
/// whose permanents remember it. Read before the move, which ends the spell's memos.
#[inline]
pub(super) fn cast_from<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    from: Zone,
) -> Option<Zone> {
    if from == Zone::Stack && t.can(Capability::RemembersCastZone) {
        s.cast_from(slot)
    } else {
        None
    }
}

/// Has the permanent in `slot`, which just entered from `from`, remember where it came from.
#[inline]
pub(super) fn remember<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    from: Zone,
    cast_from: Option<Zone>,
) -> Result<(), Full> {
    // A permanent spell that resolves becomes the permanent (see CR 608.3), and only a copy of a
    // spell, which is a token, was not cast (see CR 707.10).
    if from == Zone::Stack && t.can(Capability::RemembersCast) && !s.object(slot).is_token() {
        s.remember(slot, Memo::Cast)?;
    }
    if let Some(zone) = cast_from {
        s.remember(slot, Memo::CastFrom(zone))?;
    }
    if from != Zone::Stack && t.can(Capability::RemembersEntryZone) {
        s.remember(slot, Memo::EnteredFrom(from))?;
    }
    Ok(())
}
