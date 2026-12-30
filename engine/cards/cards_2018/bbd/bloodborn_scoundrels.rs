// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodborn Scoundrels {5}{B}
//! Creature — Vampire Rogue, 4/4
//!
//! Assist (Another player can pay up to {5} of this spell's cost.)
//! When this creature enters, target opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodbornScoundrels
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 2),
            gain_life(you(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .casting(&[CastingOption::Assist])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
