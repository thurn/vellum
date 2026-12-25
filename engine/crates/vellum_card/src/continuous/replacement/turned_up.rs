//! What a permanent does as it is turned face up ([`Replaced::ThisTurnedFaceUp`]).

use super::{Replaced, Replacement, Rewrite};
use crate::Amount;
use crate::counter::CounterKind;

impl Replacement {
    /// "As this creature is turned face up, put N [kind] counters on it." ([CR 708.11]): "If a
    /// face-down permanent would have an 'As [this permanent] is turned face up . . .' ability
    /// after it's turned face up, that ability is applied while that permanent is being turned
    /// face up, not afterward." So the counters are there before anything triggers, and nobody
    /// can respond. The amount is a number, or an [`Amount::Count`] of permanents on the
    /// battlefield, which counts them at that moment: the card table refuses any other. Bubble
    /// Smuggler has it.
    ///
    /// "As this creature enters or is turned face up, put X +1/+1 counters on it" (Crowd-Control
    /// Warden) is [`Replacement::enters_with_counters`] and then this one, with the same kind and
    /// amount, [`crate::Ability::in_paragraph_before`].
    ///
    /// [CR 708.11]: https://yawgatog.com/resources/magic-rules/#R70811
    pub const fn turned_face_up_with_counters(
        kind: CounterKind,
        n: &'static Amount,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::ThisTurnedFaceUp,
            rewrite: Rewrite::EntersWithCounters(kind, n),
        }
    }
}
