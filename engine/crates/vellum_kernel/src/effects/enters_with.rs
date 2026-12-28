//! Additional counters a resolved effect gives the permanent a spell becomes: "When you next
//! cast a creature spell this turn, that creature enters with an additional +1/+1 counter on
//! it."
//!
//! Each is one entry on the spell, with the payload [`Payload::EntersWith`], or
//! [`Payload::EntersWithBy`] where the number is read as the permanent enters. It ends as the
//! spell leaves the stack, once the permanent has been given its counters, so a spell that is
//! countered gives none, and neither does its card if it enters some other way later
//! (see CR 400.7).
//!
//! Implements: none. Stores counts the rules module for entering permanents reads.

use vellum_card::CounterKind;

use crate::layout::{Layout, Small};
use crate::mana_memory::RestrictionId;
use crate::object::ObjectRef;
use crate::state::State;

use super::{Affects, Kinds, Payload};

/// What one effect gives the permanent.
#[derive(Clone, Copy, Debug)]
pub enum EntryCounters<L: Layout = Small> {
    /// This many counters of a kind.
    Fixed(CounterKind, L::Count),
    /// The counters that the rider of a restriction on mana says, whose number is read as the
    /// permanent enters ([`vellum_card::Rider::EntersWithCountersBy`]).
    By(RestrictionId),
}

impl<L: Layout> State<L> {
    /// The additional counters that resolved effects give the permanent `spell` becomes, in
    /// the order the effects began. With no such effect live, one AND.
    #[inline]
    pub fn entry_counters(
        &self,
        spell: ObjectRef<L>,
    ) -> impl Iterator<Item = EntryCounters<L>> + '_ {
        let affected = Affects::object(spell);
        (self.effects.of(Kinds::ENTERS_WITH).iter())
            .filter(move |e| e.affected == affected)
            .filter_map(|e| {
                if let Payload::EntersWith(kind, count) = e.payload {
                    Some(EntryCounters::Fixed(kind, count))
                } else if let Payload::EntersWithBy(restriction) = e.payload {
                    Some(EntryCounters::By(restriction))
                } else {
                    None
                }
            })
    }
}
