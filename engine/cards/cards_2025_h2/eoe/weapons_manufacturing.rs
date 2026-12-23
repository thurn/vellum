// Generated from the card store by `just card header`: notes go below the end marker.
//! Weapons Manufacturing {1}{R}
//! Enchantment
//!
//! Whenever a nontoken artifact you control enters, create a colorless artifact token named
//! Munitions with "When this token leaves the battlefield, it deals 2 damage to any target."
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// The colorless artifact token named Munitions.
static MUNITIONS: CardDef = Token::Munitions
    .abilities(&[Ability::triggered(&Trigger::LEAVES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();

pub static CARD: CardDef = Printed::WeaponsManufacturing
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        Subject::A(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            nontoken(),
            yours(),
        ])),
    ))
    .effect(&create_tokens(you(), &MUNITIONS, 1))])
    .card()
    .creating(&[&MUNITIONS]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
