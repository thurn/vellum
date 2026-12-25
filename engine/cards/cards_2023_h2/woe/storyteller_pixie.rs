// Generated from the card store by `just card header`: notes go below the end marker.
//! Storyteller Pixie {3}{U}
//! Creature — Faerie Wizard, 3/3
//!
//! Flying
//! Whenever you cast an Adventure spell, draw a card.
// End of the generated card header.
// Provisional (unread 4d4be26594e8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StorytellerPixie
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Subtype(Subtype::Adventure),
    ))
    .effect(&draw(you(), 1))])
    .card();
