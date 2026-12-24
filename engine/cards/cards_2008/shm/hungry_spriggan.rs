// Generated from the card store by `just card header`: notes go below the end marker.
//! Hungry Spriggan {2}{G}
//! Creature — Goblin Warrior, 1/1
//!
//! Trample
//! Whenever this creature attacks, it gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (unread ca53791650ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HungrySpriggan
    .keywords(Keywords::TRAMPLE)
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(3, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
