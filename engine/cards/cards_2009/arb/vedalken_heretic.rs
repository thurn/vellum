// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Heretic {G}{U}
//! Creature — Vedalken Rogue, 1/1
//!
//! Whenever this creature deals damage to an opponent, you may draw a card.
// End of the generated card header.
// Provisional (unread c113ff74d6ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenHeretic
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT)
        .effect(&may(you(), &draw(you(), 1)))])
    .card();
