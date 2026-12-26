// Generated from the card store by `just card header`: notes go below the end marker.
//! Brilliant Restoration {3}{W}{W}{W}{W}
//! Sorcery
//!
//! Return all artifact and enchantment cards from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrilliantRestoration
    .abilities(&[Ability::spell().effect(&return_to_battlefield(cards_in(
        Zone::Graveyard,
        &you(),
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]),
    )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
