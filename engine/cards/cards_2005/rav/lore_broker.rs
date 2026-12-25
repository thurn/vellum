// Generated from the card store by `just card header`: notes go below the end marker.
//! Lore Broker {1}{U}
//! Creature — Human Rogue, 1/2
//!
//! {T}: Each player draws a card, then discards a card.
// End of the generated card header.
// Provisional (unread 0ddd50796e95, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoreBroker
    .abilities(&[Ability::activated(Cost::TAP)
        .joined(&[vellum_card::Join::Then])
        .effect(&sequence(&[
            draw(each_player(), 1),
            discard(each_player(), 1),
        ]))])
    .card();
