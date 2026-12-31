// Generated from the card store by `just card header`: notes go below the end marker.
//! Lobotomy {2}{U}{B}
//! Sorcery
//!
//! Target player reveals their hand, then you choose a card other than a basic land card from it.
//! Search that player's graveyard, hand, and library for all cards with the same name as the chosen
//! card and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_A_BASIC_LAND: Filter = Filter::Not(&Filter::All(&[
    Filter::Supertypes(Supertypes::BASIC),
    land(),
]));

pub static CARD: CardDef = Printed::Lobotomy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), NOT_A_BASIC_LAND),
                Prompt::new(Purpose::Choose).most(1),
            ),
            search_zones(
                you(),
                &target_player(),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::SameNameAs(&those()),
                Found::ExileAll,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
