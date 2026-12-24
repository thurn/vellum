// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroes' Bane {3}{G}{G}
//! Creature — Hydra, 0/0
//!
//! This creature enters with four +1/+1 counters on it.
//! {2}{G}{G}: Put X +1/+1 counters on this creature, where X is its power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeroesBane
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(4),
        )),
        Ability::activated(Cost::mana(mana("{2}{G}{G}")))
            .where_x()
            .effect(&Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Power(Objects::This),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
