// Generated from the card store by `just card header`: notes go below the end marker.
//! Paladin of Atonement {1}{W}
//! Creature — Vampire Knight, 1/1
//!
//! At the beginning of each upkeep, if you lost life last turn, put a +1/+1 counter on this
//! creature.
//! When this creature dies, you gain life equal to its toughness.
// End of the generated card header.
// Provisional (unread ad8e52312dad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PaladinOfAtonement
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeLost, Span::LastTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(Objects::This),
        }),
    ])
    .card();
