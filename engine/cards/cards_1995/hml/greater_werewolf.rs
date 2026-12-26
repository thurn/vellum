// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Werewolf {4}{B}
//! Creature — Werewolf, 2/4
//!
//! At end of combat, put a -0/-2 counter on each creature blocking or blocked by this creature.
// End of the generated card header.
// Provisional (unread ff5c0451cf74, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreaterWerewolf
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer)).effect(
            &add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InCombatWith(CombatSide::Either, &this()),
                ])),
                CounterKind::MinusZeroMinusTwo,
                1,
            ),
        ),
    ])
    .card();
