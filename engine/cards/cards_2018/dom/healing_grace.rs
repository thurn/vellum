// Generated from the card store by `just card header`: notes go below the end marker.
//! Healing Grace {W}
//! Instant
//!
//! Prevent the next 3 damage that would be dealt to any target this turn by a source of your
//! choice. You gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HealingGrace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            prevent_damage(
                Recipients::target(vellum_card::SpecIx::new(0)),
                Prevention::Next(3),
                Some(&Filter::Any),
                PreventSide::To,
                false,
            ),
            gain_life(you(), 3),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
