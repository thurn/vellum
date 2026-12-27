// Generated from the card store by `just card header`: notes go below the end marker.
//! Voices from the Void {4}{B}
//! Sorcery
//!
//! Domain — Target player discards a card for each basic land type among lands you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoicesFromTheVoid
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Discard {
            player: target_player(),
            count: Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ),
        })])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
