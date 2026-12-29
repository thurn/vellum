//! Triggers on cards put into a library and on milling batches.

use super::{Subject, Trigger, TriggerEvent};
use crate::effect::Players;
use crate::filter::Filter;

impl Trigger {
    /// "Whenever one or more cards that `card` accepts are put into a library from anywhere"
    /// ([`TriggerEvent::PutIntoLibrary`]). Reordering cards already in a library does not
    /// trigger this.
    pub const fn put_into_library(card: Filter) -> Trigger {
        Trigger::of(TriggerEvent::PutIntoLibrary, Subject::A(card)).batched()
    }

    /// "Whenever [whose] mill one or more cards" ([`TriggerEvent::MillsBatch`]): once per
    /// player per mill instruction in which at least one card was milled.
    pub const fn mills_batch(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::MillsBatch, Subject::A(Filter::Any))
            .whose(whose)
            .batched()
    }
}
