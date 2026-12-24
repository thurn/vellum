// Generated from the card store by `just card header`: notes go below the end marker.
//! Wake Thrasher {2}{U}
//! Creature — Merfolk Soldier, 1/1
//!
//! Whenever a permanent you control becomes untapped, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 654e6cd64425, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakeThrasher
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_untapped(vellum_card::Subject::A(Filter::Whose(&Players::You))) },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
