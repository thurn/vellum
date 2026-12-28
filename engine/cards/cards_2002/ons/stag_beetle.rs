// Generated from the card store by `just card header`: notes go below the end marker.
//! Stag Beetle {3}{G}{G}
//! Creature — Insect, 0/0
//!
//! This creature enters with X +1/+1 counters on it, where X is the number of other creatures on
//! the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StagBeetle
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::InZone(Zone::Battlefield),
        ])))),
    ))
    .where_x()])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
