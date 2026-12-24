// Generated from the card store by `just card header`: notes go below the end marker.
//! Sire of the Storm {4}{U}{U}
//! Creature — Spirit, 3/3
//!
//! Flying
//! Whenever you cast a Spirit or Arcane spell, you may draw a card.
// End of the generated card header.
// Provisional (unread ec1c9036c00f, rulings, ui): `just set debt` says what is left to settle.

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
