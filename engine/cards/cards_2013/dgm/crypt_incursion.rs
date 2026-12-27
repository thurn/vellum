// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt Incursion {2}{B}
//! Instant
//!
//! Exile all creature cards from target player's graveyard. You gain 3 life for each card exiled
//! this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryptIncursion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            exile(cards_in(
                Zone::Graveyard,
                &target_player(),
                Filter::Types(Types::CREATURE),
            )),
            Effect::GainLife {
                player: you(),
                amount: Amount::Times(3, &Amount::ThatMany),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
