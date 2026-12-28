// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunted Horror {B}{B}
//! Creature — Horror, 7/7
//!
//! Trample
//! When this creature enters, target opponent creates two 3/3 green Centaur creature tokens with
//! protection from black.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hunted Horror
use vellum_card::SpecIx;
static CENTAUR: CardDef = Token::CentaurToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();

pub static CARD: CardDef = Printed::HuntedHorror
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&create_tokens(Players::Target(SpecIx::new(0)), &CENTAUR, 2))])
    .card()
    .creating(&[&CENTAUR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
