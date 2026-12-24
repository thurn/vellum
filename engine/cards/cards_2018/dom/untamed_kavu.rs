// Generated from the card store by `just card header`: notes go below the end marker.
//! Untamed Kavu {1}{G}
//! Creature — Kavu, 2/2
//!
//! Kicker {3} (You may pay an additional {3} as you cast this spell.)
//! Vigilance, trample
//! If this creature was kicked, it enters with three +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread b89c774cc3c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UntamedKavu
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(3),
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
