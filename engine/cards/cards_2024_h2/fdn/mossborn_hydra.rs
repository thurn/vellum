// Generated from the card store by `just card header`: notes go below the end marker.
//! Mossborn Hydra {2}{G}
//! Creature — Elemental Hydra, 0/0
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! This creature enters with a +1/+1 counter on it.
//! Landfall — Whenever a land you control enters, double the number of +1/+1 counters on this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MossbornHydra
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&double_counters(this(), CounterKind::PlusOne)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
