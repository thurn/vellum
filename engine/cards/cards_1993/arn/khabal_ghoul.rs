// Generated from the card store by `just card header`: notes go below the end marker.
//! Khabál Ghoul {2}{B}
//! Creature — Zombie, 1/1
//!
//! At the beginning of each end step, put a +1/+1 counter on this creature for each creature that
//! died this turn.
// End of the generated card header.
// Provisional (unread fc3c0a2afdfd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KhabalGhoul
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            },
        ),
    ])
    .card();
