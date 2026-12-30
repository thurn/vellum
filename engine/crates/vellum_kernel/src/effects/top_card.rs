//! Effects that last "for as long as that card remains on top of your library"
//! ([`Duration::WhileTopOfLibrary`]). Each names the card it follows, as the object its permission is
//! about or as the other object of a rule change on a player ([`Payload::RuleWith`]), and ends for
//! good once that card is not the top card of its library (see CR 611.2b).
//!
//! Implements: none. Finds the effects whose card is no longer on top.

use super::kinds::Kinds;
use super::{ContinuousEffect, Payload};
use crate::layout::{Layout, Queue as _};
use crate::state::{ObjectRef, State, Zone};
use crate::store::Duration;

impl<L: Layout> State<L> {
    /// Ends each effect of [`Duration::WhileTopOfLibrary`] whose card is not on top of its library
    /// now: it was drawn or played, it is a new object since a shuffle (see CR 400.7), or another
    /// card is above it. The rules call it before anything reads such an effect, and a zone move calls it
    /// as a card enters a library and before one leaves, as the card above may be gone again by then.
    #[inline]
    pub fn end_off_top(&mut self) {
        if (self.effects.of(Kinds::RULE | Kinds::CAST).iter())
            .any(|e| e.duration == Duration::WhileTopOfLibrary)
        {
            self.end_each_off_top();
        }
    }

    #[cold]
    #[inline(never)]
    fn end_each_off_top(&mut self) {
        let lapsed: Vec<ObjectRef<L>> = (self.effects.entries.as_slice().iter())
            .filter(|e| e.duration == Duration::WhileTopOfLibrary)
            .filter_map(followed)
            .filter(|&card| !self.is_top_card(card))
            .collect();
        if lapsed.is_empty() {
            return;
        }
        let done = self.effects.end(|e| {
            e.duration != Duration::WhileTopOfLibrary
                || !followed(e).is_some_and(|card| lapsed.contains(&card))
        });
        self.settle_ended(done);
    }

    /// Whether `card` is still the object it was, on top of the library it is in.
    fn is_top_card(&self, card: ObjectRef<L>) -> bool {
        self.is_current(card) && {
            let object = self.object(card.slot);
            object.zone() == Zone::Library
                && self.library_cards_from_top(object.pile_seat()).next() == Some(card.slot)
        }
    }
}

/// The card that an effect of [`Duration::WhileTopOfLibrary`] follows.
fn followed<L: Layout>(e: &ContinuousEffect<L>) -> Option<ObjectRef<L>> {
    if let Payload::RuleWith(_, card) = e.payload {
        Some(card)
    } else {
        e.affected.as_object()
    }
}
