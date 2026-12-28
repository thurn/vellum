// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Searchlight {3}
//! Artifact
//!
//! {T}: Choose a player. That player adds one mana of any color they choose.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralSearchlight
    .abilities(&[Ability::mana_of_any_color_for_chosen_player(
        Cost::of_parts(&[CostPart::TAP]),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the chosen opponent picks the color of the mana")
                .battlefield(P0, &[Card::SpectralSearchlight])
                .actions(&[
                    ME.activates(Card::SpectralSearchlight, 0),
                    ME.chooses_player(THEM),
                    THEM.chooses_color(Colors::GREEN),
                    THEM.mana(ManaColor::Green, 1),
                    ME.mana(ManaColor::Green, 0),
                ]),
        ];
}
