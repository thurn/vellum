//! Whether an object is as it was in an earlier position of the same game, so that what was
//! worked out from it then still holds: a session draws again only the objects that changed
//! since the view before.
//!
//! Implements: none. Compares two positions and changes neither.

use crate::ids::Seat;
use crate::layout::Layout;
use crate::object::{AbilityMask as _, Object};
use crate::state::State;

impl<L: Layout> State<L> {
    /// Whether the stores that hold facts about objects (effects, memos, counters, granted
    /// abilities, delayed abilities) and the players in the game are as they were in `before`.
    /// [`State::object_unchanged`] means something only while they are.
    pub fn stores_unchanged(&self, before: &State<L>) -> bool {
        self.effects == before.effects
            && self.memos == before.memos
            && self.counters == before.counters
            && self.grants == before.grants
            && self.elsewhere == before.elsewhere
            && self.delayed == before.delayed
            && self.seating == before.seating
    }

    /// Whether the object in `slot` is the one it was in `before`, with the same record, the
    /// same layer results if it is on the battlefield, and known to the same players. It is so
    /// while [`State::stores_unchanged`] says the rest of what is stored about it is the same.
    ///
    /// Its place among the permanents may differ. A permanent that something grants an ability
    /// is always called changed, because the ability may be one that a card in another zone
    /// lends it, which this does not compare.
    pub fn object_unchanged(&self, before: &State<L>, slot: L::Slot) -> bool {
        let Object {
            card,
            incarnation,
            zone,
            owner,
            base_controller,
            flags,
            damage,
            counters,
            attached_to,
            timestamp,
            face,
            combat,
            battlefield_index: _,
            multiplicity,
        } = self.object(slot);
        let was = before.object(slot);
        *zone == was.zone
            && *card == was.card
            && *incarnation == was.incarnation
            && *owner == was.owner
            && *base_controller == was.base_controller
            && *flags == was.flags
            && *damage == was.damage
            && *counters == was.counters
            && *attached_to == was.attached_to
            && *timestamp == was.timestamp
            && *face == was.face
            && *combat == was.combat
            && *multiplicity == was.multiplicity
            && self.paired_with(slot) == before.paired_with(slot)
            && (self.seated().in_seat_order())
                .all(|seat: Seat| self.knows(seat, slot) == before.knows(seat, slot))
            && match (
                self.battlefield_position(slot),
                before.battlefield_position(slot),
            ) {
                (None, None) => true,
                (Some(now), Some(then)) => {
                    self.derived[now].granted.is_empty()
                        && self.derived[now] == before.derived[then]
                }
                _ => false,
            }
    }
}
