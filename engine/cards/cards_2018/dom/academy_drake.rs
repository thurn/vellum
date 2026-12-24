// Generated from the card store by `just card header`: notes go below the end marker.
//! Academy Drake {2}{U}
//! Creature — Drake, 2/2
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! Flying
//! If this creature was kicked, it enters with two +1/+1 counters on it.
// End of the generated card header.
// Phase draft 7c76fe699ccd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcademyDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
