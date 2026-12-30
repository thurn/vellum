// Generated from the card store by `just card header`: notes go below the end marker.
//! Addle {1}{B}
//! Sorcery
//!
//! Choose a color. Target player reveals their hand and you choose a card of that color from it.
//! That player discards that card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Addle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::Color),
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::Chosen(ChosenKind::Color),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]))])
    .card();
