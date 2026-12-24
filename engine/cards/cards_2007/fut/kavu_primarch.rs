// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Primarch {3}{G}
//! Creature — Kavu, 3/3
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! If this creature was kicked, it enters with four +1/+1 counters on it.
// End of the generated card header.
// Phase draft ea57676bca53: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuPrimarch
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(4),
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
