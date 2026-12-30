// Generated from the card store by `just card header`: notes go below the end marker.
//! Acorn Catapult {4}
//! Artifact
//!
//! {1}, {T}: This artifact deals 1 damage to any target. That permanent's controller or that player
//! creates a 1/1 green Squirrel creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::AcornCatapult
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(1),
                create_tokens(Players::TargetOrController(SpecIx::new(0)), &SQUIRREL, 1),
            ]))],
    )
    .card()
    .creating(&[&SQUIRREL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
