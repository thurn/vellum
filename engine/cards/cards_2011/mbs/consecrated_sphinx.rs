// Generated from the card store by `just card header`: notes go below the end marker.
//! Consecrated Sphinx {4}{U}{U}
//! Creature — Sphinx, 4/6
//!
//! Flying
//! Whenever an opponent draws a card, you may draw two cards.
// End of the generated card header.
// Phase draft 6a75dd1b4207: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsecratedSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::EachOpponent) })
            .effect(&may(you(), &draw(you(), 2))),
    ])
    .card();
