// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamcatcher {U}
//! Creature — Spirit, 1/1
//!
//! Whenever you cast a Spirit or Arcane spell, you may sacrifice this creature. If you do, draw a
//! card.
// End of the generated card header.
// Provisional (unread 31cb1a2d02de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dreamcatcher
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&sequence(&[
        may(you(), &sacrifice(this())),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
