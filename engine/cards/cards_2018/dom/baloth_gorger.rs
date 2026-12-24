// Generated from the card store by `just card header`: notes go below the end marker.
//! Baloth Gorger {2}{G}{G}
//! Creature — Beast, 4/4
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! If this creature was kicked, it enters with three +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread f7ade94d9489, rulings, ui): `just set debt` says what is left to settle.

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
