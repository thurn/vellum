// Generated from the card store by `just card header`: notes go below the end marker.
//! Romantic Rendezvous {1}{R}
//! Sorcery
//!
//! Discard a card, then draw two cards.
// End of the generated card header.
// Provisional (unread a0e704064f93, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RomanticRendezvous
    .abilities(&[Ability::spell().effect(&sequence(&[discard(you(), 1), draw(you(), 2)]))])
    .card();
