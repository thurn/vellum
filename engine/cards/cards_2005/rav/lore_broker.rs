// Generated from the card store by `just card header`: notes go below the end marker.
//! Lore Broker {1}{U}
//! Creature — Human Rogue, 1/2
//!
//! {T}: Each player draws a card, then discards a card.
// End of the generated card header.
// Provisional (unread 798bfa3343b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoreBroker
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        draw(each_player(), 1),
        discard(each_player(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
