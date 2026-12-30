// Generated from the card store by `just card header`: notes go below the end marker.
//! Allied Strategies {4}{U}
//! Sorcery
//!
//! Domain — Target player draws a card for each basic land type among lands they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlliedStrategies
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Draw {
            player: target_player(),
            count: Amount::Distinct(
                Quality::BasicLandType,
                &permanents_controlled_by(&target_player(), Filter::Types(Types::LAND)),
            ),
        })])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
