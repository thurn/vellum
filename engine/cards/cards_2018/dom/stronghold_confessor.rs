// Generated from the card store by `just card header`: notes go below the end marker.
//! Stronghold Confessor {B}
//! Creature — Human Cleric, 1/1
//!
//! Kicker {3} (You may pay an additional {3} as you cast this spell.)
//! Menace (This creature can't be blocked except by two or more creatures.)
//! If this creature was kicked, it enters with two +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread f5b3ec1afc0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrongholdConfessor
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
