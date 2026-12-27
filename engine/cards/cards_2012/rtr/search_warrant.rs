// Generated from the card store by `just card header`: notes go below the end marker.
//! Search Warrant {W}{U}
//! Sorcery
//!
//! Target player reveals their hand. You gain life equal to the number of cards in that player's
//! hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearchWarrant
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&hand_of(&target_player())),
            },
        ]))])
    .card();
