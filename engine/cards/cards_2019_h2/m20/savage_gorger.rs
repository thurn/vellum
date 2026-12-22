// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Gorger {1}{B}{B}
//! Creature — Vampire, 1/1
//!
//! Flying
//! At the beginning of your end step, if an opponent lost life this turn, put a +1/+1 counter on
//! this creature. (Damage causes loss of life.)
// End of the generated card header.
// Phase draft 920568770ab5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageGorger
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
