// Generated from the card store by `just card header`: notes go below the end marker.
//! Persecute {2}{B}{B}
//! Sorcery
//!
//! Choose a color. Target player reveals their hand and discards all cards of that color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Persecute
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::Color),
            reveal(hand_of(&target_player())),
            discard_cards(cards_in(
                Zone::Hand,
                &target_player(),
                Filter::Chosen(ChosenKind::Color),
            )),
        ]))])
    .card();
