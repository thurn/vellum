//! What a permanent does instead of untapping in its controller's untap step
//! ([`Replaced::ThisUntapsInUntapStep`], [`Replaced::UntapsInUntapStep`]).

use super::{Replaced, Replacement, Rewrite};
use crate::counter::CounterKind;
use crate::filter::Filter;

impl Replacement {
    /// "If this would untap during your untap step, remove a [kind] counter from it instead. If
    /// you do, untap it." ([CR 614.1a]): "Effects that use the word “instead” are replacement
    /// effects." With no such counter it stays tapped ([CR 614.6]): "If an event is replaced, it
    /// never happens." The untap that follows is an event of its own, so two such abilities each
    /// take a counter, and a stun counter then replaces it. Nothing asks the player. An Aura
    /// gives it to the creature it enchants. Bewitching Leechcraft.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
    pub const fn untaps_by_removing(kind: CounterKind) -> Replacement {
        Replacement {
            replaces: Replaced::ThisUntapsInUntapStep,
            rewrite: Rewrite::RemoveCounterToUntap(kind),
        }
    }

    /// "If a permanent [`permanents` accepts] would untap during its controller's untap step, remove
    /// all [kind] counters from it instead." ([CR 614.6]): "If an event is replaced, it never
    /// happens." It stays tapped, and untaps in the next untap step unless `permanents` accepts it
    /// again. Which permanents would untap is settled first ([CR 502.3]): "the active player
    /// determines which permanents they control will untap." So one that stays tapped for another
    /// reason keeps its counters. An untap by an effect is not replaced. Freyalise's Winds.
    ///
    /// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
    /// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
    pub const fn loses_counters_instead_of_untapping(
        permanents: &'static Filter,
        kind: CounterKind,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::UntapsInUntapStep(permanents),
            rewrite: Rewrite::RemoveAllCountersInsteadOfUntapping(kind),
        }
    }
}

impl crate::Ability {
    /// The kind of counter this ability has its permanent lose to untap in its controller's
    /// untap step ([`Replacement::untaps_by_removing`]).
    #[inline]
    pub const fn removes_to_untap(&self) -> Option<CounterKind> {
        match self.replacement() {
            Some(Replacement {
                replaces: Replaced::ThisUntapsInUntapStep,
                rewrite: Rewrite::RemoveCounterToUntap(kind),
            }) => Some(*kind),
            _ => None,
        }
    }
}
