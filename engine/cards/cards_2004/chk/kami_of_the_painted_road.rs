// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of the Painted Road {4}{W}
//! Creature — Spirit, 3/3
//!
//! Whenever you cast a Spirit or Arcane spell, this creature gains protection from the color of
//! your choice until end of turn.
// End of the generated card header.
// Provisional (unread 0cc6bb561f4d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfThePaintedRoad
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&modify(
        this(),
        &[Modification::AddProtection(Protection::ChosenColor)],
        Duration::EndOfTurn,
    ))])
    .card();
