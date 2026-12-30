// Generated from the card store by `just card header`: notes go below the end marker.
//! Breaching Leviathan {7}{U}{U}
//! Creature — Leviathan, 9/9
//!
//! When this creature enters, if you cast it from your hand, tap all nonblue creatures. Those
//! creatures don't untap during their controllers' next untap steps.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONBLUE_CREATURES: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Not(&Filter::Colors(Colors::BLUE)),
]));

pub static CARD: CardDef = Printed::BreachingLeviathan
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
        .effect(&sequence(&[
            Effect::Tap(NONBLUE_CREATURES),
            skip_next_untap(NONBLUE_CREATURES),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
