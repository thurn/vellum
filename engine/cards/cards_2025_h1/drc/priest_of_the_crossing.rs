// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of the Crossing {3}{W}
//! Creature — Zombie Bird Cleric, 3/3
//!
//! Flying
//! At the beginning of each end step, put X +1/+1 counters on each creature you control, where X is
//! the number of creatures that died under your control this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriestOfTheCrossing
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .where_x()
            .effect(&Effect::AddCounters {
                objects: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                kind: CounterKind::PlusOne,
                count: Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn),
            }),
    ])
    .card();
