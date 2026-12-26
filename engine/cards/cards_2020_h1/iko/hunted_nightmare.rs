// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunted Nightmare {1}{B}{B}
//! Creature — Nightmare, 4/5
//!
//! Menace
//! When this creature enters, target opponent puts a deathtouch counter on a creature they control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HuntedNightmare
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose(
                Players::Target(SpecIx::new(0)),
                cards_in(
                    Zone::Battlefield,
                    &Players::Target(SpecIx::new(0)),
                    creature(),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            add_counters(those(), CounterKind::Deathtouch, 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
