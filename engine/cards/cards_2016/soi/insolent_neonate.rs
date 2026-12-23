// Generated from the card store by `just card header`: notes go below the end marker.
//! Insolent Neonate {R}
//! Creature — Vampire, 1/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Discard a card, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Phase draft 9a220473f27f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsolentNeonate
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::discard(Filter::Any),
        CostPart::SACRIFICE,
    ]))
    .effect(&draw(you(), 1))])
    .card();
