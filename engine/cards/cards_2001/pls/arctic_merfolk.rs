// Generated from the card store by `just card header`: notes go below the end marker.
//! Arctic Merfolk {1}{U}
//! Creature — Merfolk, 1/1
//!
//! Kicker—Return a creature you control to its owner's hand. (You may return a creature you control
//! to its owner's hand in addition to any other costs as you cast this spell.)
//! If this creature was kicked, it enters with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcticMerfolk
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts: &[CostPart::return_to_hand(creature())],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
