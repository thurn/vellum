// Generated from the card store by `just card header`: notes go below the end marker.
//! Desecration Demon {2}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying
//! At the beginning of each combat, any opponent may sacrifice a creature of their choice. If a
//! player does, tap this creature and put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesecrationDemon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::EachPlayer,
    ))
    .effect(&sequence(&[
        for_each_player(
            Players::EachOpponent,
            &may(
                that_player(),
                &sacrifice_chosen(that_player(), creature(), 1),
            ),
        ),
        if_then(
            Condition::Compare(
                Amount::ThoseOf(Players::EachOpponent),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &sequence(&[
                Effect::Tap(this()),
                add_counters(this(), CounterKind::PlusOne, 1),
            ]),
        ),
    ]))])
    .card();
