// Generated from the card store by `just card header`: notes go below the end marker.
//! Child of the Volcano {3}{R}
//! Creature — Elemental, 3/3
//!
//! Trample
//! At the beginning of your end step, if you descended this turn, put a +1/+1 counter on this
//! creature. (You descended if a permanent card was put into your graveyard from anywhere.)
// End of the generated card header.
// Phase draft 259ac0f95afe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChildOfTheVolcano
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::Descended, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
