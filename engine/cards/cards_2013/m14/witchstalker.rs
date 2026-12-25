// Generated from the card store by `just card header`: notes go below the end marker.
//! Witchstalker {1}{G}{G}
//! Creature — Wolf, 3/3
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Whenever an opponent casts a blue or black spell during your turn, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread 0a492e56b914, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Witchstalker
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::casts(
                Players::EachOpponent,
                Filter::Colors(Colors::BLUE.union(Colors::BLACK)),
            )
        },
    )
    .triggers_while(&Condition::TurnOf(Players::You))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
