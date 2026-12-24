// Generated from the card store by `just card header`: notes go below the end marker.
//! Ardent Soldier {1}{W}
//! Creature — Human Soldier, 1/2
//!
//! Kicker {2} (You may pay an additional {2} as you cast this spell.)
//! Vigilance
//! If this creature was kicked, it enters with a +1/+1 counter on it.
// End of the generated card header.
// Phase draft b40e2e4c389b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArdentSoldier
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
