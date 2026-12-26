// Generated from the card store by `just card header`: notes go below the end marker.
//! Bishop of the Bloodstained {3}{B}{B}
//! Creature — Vampire Cleric, 3/3
//!
//! When this creature enters, target opponent loses 1 life for each Vampire you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BishopOfTheBloodstained
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&Effect::LoseLife {
            player: target_player(),
            amount: Amount::Times(
                1,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                ]))),
            ),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
