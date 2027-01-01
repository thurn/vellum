// Generated from the card store by `just card header`: notes go below the end marker.
//! Archfiend of the Dross {2}{B}{B}
//! Creature — Phyrexian Demon, 6/6
//!
//! Flying
//! This creature enters with four oil counters on it.
//! At the beginning of your upkeep, remove an oil counter from this creature. Then if it has no oil
//! counters on it, you lose the game.
//! Whenever a creature an opponent controls dies, its controller loses 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENTS_CREATURE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::ArchfiendOfTheDross
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(4),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            remove_counters(this(), CounterKind::Oil, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Oil),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
                &Effect::Turn(TurnEffect::LoseGame(you())),
            ),
        ])),
        Ability::triggered(&OPPONENTS_CREATURE_DIES)
            .effect(&lose_life(controller_of(that_card()), 2)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1)
            .joined(&[Join::StopThen])
            .refers(&[(1, Reference::It), (2, Reference::It)]),
        Wording::of(2).refers(&[(0, Reference::It)]),
    ])
    .card();
