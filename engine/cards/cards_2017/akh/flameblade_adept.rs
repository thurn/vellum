// Generated from the card store by `just card header`: notes go below the end marker.
//! Flameblade Adept {R}
//! Creature — Jackal Warrior, 1/2
//!
//! Menace
//! Whenever you cycle or discard a card, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 1169ef2f4eb5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamebladeAdept
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
