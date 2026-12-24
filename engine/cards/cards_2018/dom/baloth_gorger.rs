// Generated from the card store by `just card header`: notes go below the end marker.
//! Baloth Gorger {2}{G}{G}
//! Creature — Beast, 4/4
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! If this creature was kicked, it enters with three +1/+1 counters on it.
// End of the generated card header.
// Phase draft f7ade94d9489: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalothGorger
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(3),
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
