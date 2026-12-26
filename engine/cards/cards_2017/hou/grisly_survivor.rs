// Generated from the card store by `just card header`: notes go below the end marker.
//! Grisly Survivor {2}{B}
//! Creature — Minotaur Warrior, 2/3
//!
//! Whenever you cycle or discard a card, this creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread a54489645f8a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrislySurvivor
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
