// Generated from the card store by `just card header`: notes go below the end marker.
//! Azor's Elocutors {3}{W/U}{W/U}
//! Creature — Human Advisor, 3/5
//!
//! At the beginning of your upkeep, put a filibuster counter on this creature. Then if this
//! creature has five or more filibuster counters on it, you win the game.
//! Whenever a source deals damage to you, remove a filibuster counter from this creature.
// End of the generated card header.
// Provisional (unread cf55fad3bcf2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::AzorsElocutors
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Filibuster, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Filibuster),
                    Comparison::AtLeast,
                    Amount::Fixed(5),
                ),
                &win_game(you()),
            ),
        ])),
        Ability::triggered(&Trigger::deals_damage_to(
            Subject::A(Filter::Any),
            Players::You,
            false,
        ))
        .effect(&remove_counters(this(), CounterKind::Filibuster, 1)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
