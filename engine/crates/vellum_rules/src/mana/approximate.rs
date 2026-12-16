//! Payability answers a `Small` game gives without computing them, because the payment does not
//! fit its layout.
//!
//! Implements: none. Records that a legality check answered "may be payable" without
//! computing it, so that the engine widens before it offers the decision.

use std::cell::Cell;

thread_local! {
    static APPROXIMATED: Cell<bool> = const { Cell::new(false) };
}

/// The answer of a payability check whose scan of the player's mana sources did not fit the
/// layout (`Full`): "may be payable", and a note that the answer was not computed.
///
/// A `Small` game that lists a spell on this answer can list one the player cannot pay for: a
/// player whose three Caverns of Souls name another creature type than a red spell's can make
/// no red mana for it. The `Large` game that the payment's own scan then widens to, which
/// computes the answer, does not list the spell, and the answer given to the `Small` decision
/// is out of range there. [`take`] lets `next` and `apply` widen before the decision is offered.
#[cold]
#[inline(never)]
pub(crate) fn assumed_payable() -> bool {
    APPROXIMATED.with(|flag| flag.set(true));
    true
}

/// Whether a payability answer was assumed since the last call, and forgets it.
#[inline]
pub(crate) fn take() -> bool {
    APPROXIMATED.with(Cell::take)
}
