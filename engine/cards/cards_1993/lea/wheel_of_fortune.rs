// Generated from the card store by `just card header`: notes go below the end marker.
//! Wheel of Fortune {2}{R}
//! Sorcery
//!
//! Each player discards their hand, then draws seven cards.
// End of the generated card header.
// Provisional (unread c61fe1c5d1db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WheelOfFortune
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Then])
        .effect(&sequence(&[
            discard_cards(hand_of(&each_player())),
            draw(each_player(), 7),
        ]))])
    .card();
