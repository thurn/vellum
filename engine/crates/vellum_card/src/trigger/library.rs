//! Triggers on cards put into a library and on milling batches.

use super::{Subject, Trigger, TriggerEvent};
use crate::effect::Players;
use crate::filter::Filter;

impl Trigger {
    /// "Whenever a spell or ability [by] control causes one or more cards to be exiled from [from]
    /// library" ([`TriggerEvent::ExiledFromLibrary`]). It triggers once for each library that one
    /// event exiles cards from ([CR 603.2c]): "However, it can trigger repeatedly if one event
    /// contains multiple occurrences." The spell or ability causes what it does as it resolves, so
    /// cards exiled as a cost of casting or activating never trigger it. The trigger's player is the
    /// library's owner, and [`crate::Objects::Carried`] is the cards, found in exile alone. The
    /// Madcap Jester.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn exiled_from_library(by: Players, from: Players) -> Trigger {
        Trigger::of(
            TriggerEvent::ExiledFromLibrary { by },
            Subject::A(Filter::Any),
        )
        .whose(from)
        .batched()
    }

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
