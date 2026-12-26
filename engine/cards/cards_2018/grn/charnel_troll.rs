// Generated from the card store by `just card header`: notes go below the end marker.
//! Charnel Troll {1}{B}{G}
//! Creature — Troll, 4/4
//!
//! Trample
//! At the beginning of your upkeep, exile a creature card from your graveyard. If you do, put a
//! +1/+1 counter on this creature. Otherwise, sacrifice it.
//! {B}{G}, Discard a creature card: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CharnelTroll
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            if_else(
                Condition::Did,
                &add_counters(this(), CounterKind::PlusOne, 1),
                &sacrifice(this()),
            ),
        ])),
        Ability::activated(Cost::of(
            mana("{B}{G}"),
            &[CostPart::discard(Filter::Types(Types::CREATURE))],
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
