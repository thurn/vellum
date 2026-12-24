// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Elite {G}
//! Creature — Elf, 1/1
//!
//! Kicker {8} (You may pay an additional {8} as you cast this spell.)
//! Trample
//! If this creature was kicked, it enters with five +1/+1 counters on it.
// End of the generated card header.
// Phase draft 482252cd11b7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarElite
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(5),
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{8}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
