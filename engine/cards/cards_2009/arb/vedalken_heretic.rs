// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Heretic {G}{U}
//! Creature — Vedalken Rogue, 1/1
//!
//! Whenever this creature deals damage to an opponent, you may draw a card.
// End of the generated card header.
// Phase draft c113ff74d6ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenHeretic
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT)
        .effect(&may(you(), &draw(you(), 1)))])
    .card();
