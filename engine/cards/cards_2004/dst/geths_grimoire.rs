// Generated from the card store by `just card header`: notes go below the end marker.
//! Geth's Grimoire {4}
//! Artifact — Book
//!
//! Whenever an opponent discards a card, you may draw a card.
// End of the generated card header.
// Provisional (unread ed1813d74dec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GethsGrimoire
    .abilities(&[Ability::triggered(&Trigger::discards(each_opponent()))
        .effect(&may(you(), &draw(you(), 1)))])
    .card();
