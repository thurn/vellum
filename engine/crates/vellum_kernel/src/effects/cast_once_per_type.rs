//! One free spell per nonland card type from a linked exile group
//! ([`vellum_card::Governed::CastOncePerType`]).
//!
//! Implements: none. Reads and updates the Effects store for the casting rules (see CR 601.3).

use vellum_card::Types;

use super::{Affects, Kinds, Payload};
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::object::ObjectRef;
use crate::state::State;

impl<L: Layout> State<L> {
    /// Each active [`Payload::CastOncePerType`] group for `player`: the link source of its exiled
    /// cards and the nonland card types already consumed.
    #[cold]
    #[inline(never)]
    pub fn cast_once_per_type(
        &self,
        player: Seat,
    ) -> impl Iterator<Item = (ObjectRef<L>, Types)> + '_ {
        let affected = Affects::Player(player);
        self.effects.of(Kinds::CAST).iter().filter_map(move |e| {
            let Payload::CastOncePerType(source, used) = e.payload else {
                return None;
            };
            (e.affected == affected && !e.duration.awaits_controller()).then_some((source, used))
        })
    }

    /// Consumes `card_type` in `player`'s [`Payload::CastOncePerType`] group linked to `source`,
    /// returning whether an unused entry was updated.
    #[cold]
    #[inline(never)]
    pub fn use_cast_once_per_type(
        &mut self,
        player: Seat,
        source: ObjectRef<L>,
        card_type: Types,
    ) -> bool {
        let affected = Affects::Player(player);
        for e in self.effects.entries.as_mut_slice() {
            if e.affected == affected
                && !e.duration.awaits_controller()
                && let Payload::CastOncePerType(group, used) = &mut e.payload
                && *group == source
                && !used.intersects(card_type)
            {
                *used = used.union(card_type);
                return true;
            }
        }
        false
    }
}
