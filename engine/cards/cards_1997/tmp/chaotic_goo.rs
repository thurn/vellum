// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaotic Goo {2}{R}{R}
//! Creature — Ooze, 0/0
//!
//! This creature enters with three +1/+1 counters on it.
//! At the beginning of your upkeep, you may flip a coin. If you win the flip, put a +1/+1 counter
//! on this creature. If you lose the flip, remove a +1/+1 counter from this creature.
// End of the generated card header.
// Provisional (unread 58d2e4f8aaa4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaoticGoo
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &sequence(&[
                flip_coin(you()),
                if_else(
                    if_you_win_the_flip(),
                    &add_counters(this(), CounterKind::PlusOne, 1),
                    &remove_counters(this(), CounterKind::PlusOne, 1),
                ),
            ]),
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::Name)]),
    ])
    .card();
