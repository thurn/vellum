// Generated from the card store by `just card header`: notes go below the end marker.
//! Sirocco {1}{R}
//! Instant
//!
//! Target player reveals their hand. For each blue instant card revealed this way, that player
//! discards that card unless they pay 4 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sirocco
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            for_each_object(
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Colors(Colors::BLUE)]),
                ),
                &unless(
                    &Effect::DiscardCards(Objects::Each),
                    target_player(),
                    Cost::of_parts(&[CostPart::Life(4)]),
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
