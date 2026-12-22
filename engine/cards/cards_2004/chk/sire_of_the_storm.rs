// Generated from the card store by `just card header`: notes go below the end marker.
//! Sire of the Storm {4}{U}{U}
//! Creature — Spirit, 3/3
//!
//! Flying
//! Whenever you cast a Spirit or Arcane spell, you may draw a card.
// End of the generated card header.
// Phase draft ec1c9036c00f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SireOfTheStorm
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&may(you(), &draw(you(), 1)))])
    .card();
