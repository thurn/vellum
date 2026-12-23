// Generated from the card store by `just card header`: notes go below the end marker.
//! Hobgoblin, Mantled Marauder {1}{R}
//! Legendary Creature — Goblin Human Villain, 1/2
//!
//! Flying, haste
//! Whenever you discard a card, Hobgoblin gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HobgoblinMantledMarauder
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
