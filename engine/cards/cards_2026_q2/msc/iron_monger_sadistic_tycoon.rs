// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Monger, Sadistic Tycoon {2}{B}
//! Legendary Artifact Creature — Human Villain, 2/2
//!
//! Flying
//! Whenever a creature you control connives, put a +1/+1 counter on each Villain you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronMongerSadisticTycoon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::connives(vellum_card::Subject::A(
            creature_you_control(),
        )))
        .effect(&add_counters(
            permanents(Filter::All(&[Filter::Subtype(Subtype::Villain), yours()])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
