// Generated from the card store by `just card header`: notes go below the end marker.
//! Trapfinder's Trick {1}{U}
//! Sorcery
//!
//! Target player reveals their hand and discards all Trap cards.
// End of the generated card header.
// Provisional (unread 0ccfdb5b3ef3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrapfindersTrick
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            discard_cards(cards_in(
                Zone::Hand,
                &target_player(),
                Filter::Subtype(Subtype::Trap),
            )),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
