// Generated from the card store by `just card header`: notes go below the end marker.
//! Riddlesmith {1}{U}
//! Creature — Human Artificer, 2/1
//!
//! Whenever you cast an artifact spell, you may draw a card. If you do, discard a card.
// End of the generated card header.
// Phase draft 75deb4445690: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Riddlesmith
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&sequence(&[
        may(you(), &draw(you(), 1)),
        if_then(Condition::Did, &discard(you(), 1)),
    ]))])
    .card();
