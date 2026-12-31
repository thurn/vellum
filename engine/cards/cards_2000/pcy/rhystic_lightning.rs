// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhystic Lightning {2}{R}
//! Instant
//!
//! Rhystic Lightning deals 4 damage to any target unless that permanent's controller or that player
//! pays {2}. If they do, Rhystic Lightning deals 2 damage to the permanent or player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RhysticLightning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            unless_pays(
                &Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Fixed(4),
                },
                Players::TargetOrController(SpecIx::new(0)),
                mana("{2}"),
            ),
            if_then(
                Condition::Did,
                &Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Fixed(2),
                },
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
