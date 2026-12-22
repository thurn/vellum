// Generated from the card store by `just card header`: notes go below the end marker.
//! Scaled Hulk {5}{G}
//! Creature — Spirit, 4/4
//!
//! Whenever you cast a Spirit or Arcane spell, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 567c15230226: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
