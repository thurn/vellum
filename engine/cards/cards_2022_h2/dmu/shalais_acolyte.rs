// Generated from the card store by `just card header`: notes go below the end marker.
//! Shalai's Acolyte {4}{W}
//! Creature — Angel, 3/4
//!
//! Kicker {1}{G} (You may pay an additional {1}{G} as you cast this spell.)
//! Flying
//! If this creature was kicked, it enters with two +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 08e0a02dbf2b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShalaisAcolyte
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
