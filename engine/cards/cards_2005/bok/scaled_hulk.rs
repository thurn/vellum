// Generated from the card store by `just card header`: notes go below the end marker.
//! Scaled Hulk {5}{G}
//! Creature — Spirit, 4/4
//!
//! Whenever you cast a Spirit or Arcane spell, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 567c15230226, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScaledHulk
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
