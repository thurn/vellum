// Generated from the card store by `just card header`: notes go below the end marker.
//! Riddlesmith {1}{U}
//! Creature — Human Artificer, 2/1
//!
//! Whenever you cast an artifact spell, you may draw a card. If you do, discard a card.
// End of the generated card header.
// Provisional (unread 75deb4445690, rulings, ui): `just set debt` says what is left to settle.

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
