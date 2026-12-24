// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx's Disciple {3}{U}{U}
//! Creature — Human Wizard, 2/2
//!
//! Flying
//! Inspired — Whenever this creature becomes untapped, draw a card.
// End of the generated card header.
// Provisional (unread 287946443660, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxsDisciple
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .effect(&draw(you(), 1))])
    .card();
