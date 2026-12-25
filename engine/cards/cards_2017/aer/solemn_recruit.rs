// Generated from the card store by `just card header`: notes go below the end marker.
//! Solemn Recruit {1}{W}{W}
//! Creature — Dwarf Warrior, 2/2
//!
//! Double strike
//! Revolt — At the beginning of your end step, if a permanent left the battlefield under your
//! control this turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 684eaeeac1a4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolemnRecruit
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .revolt()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
