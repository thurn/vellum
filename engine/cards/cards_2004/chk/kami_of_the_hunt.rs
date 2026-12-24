// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of the Hunt {2}{G}
//! Creature — Spirit, 2/2
//!
//! Whenever you cast a Spirit or Arcane spell, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread ef7dc1cbd23a, rulings, ui): `just set debt` says what is left to settle.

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
