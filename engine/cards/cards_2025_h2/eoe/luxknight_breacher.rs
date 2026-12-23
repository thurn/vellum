// Generated from the card store by `just card header`: notes go below the end marker.
//! Luxknight Breacher {3}{W}
//! Creature — Human Knight, 2/2
//!
//! This creature enters with a +1/+1 counter on it for each other creature and/or artifact you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OTHERS: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[
        Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
        ]),
        Filter::Whose(&Players::You),
    ]),
};

static EACH_OTHER: Amount = Amount::Count(&Objects::Other(&OTHERS));

pub static CARD: CardDef = Printed::LuxknightBreacher
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &EACH_OTHER,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
