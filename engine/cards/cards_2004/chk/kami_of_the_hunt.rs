// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of the Hunt {2}{G}
//! Creature — Spirit, 2/2
//!
//! Whenever you cast a Spirit or Arcane spell, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft ef7dc1cbd23a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfTheHunt
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
