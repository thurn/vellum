//! What a permanent does instead of untapping in its controller's untap step
//! ([`Replaced::ThisUntapsInUntapStep`]).

use super::{Replaced, Replacement, Rewrite};
use crate::counter::CounterKind;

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
