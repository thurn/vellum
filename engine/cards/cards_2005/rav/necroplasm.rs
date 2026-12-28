// Generated from the card store by `just card header`: notes go below the end marker.
//! Necroplasm {1}{B}{B}
//! Creature — Ooze, 1/1
//!
//! At the beginning of your upkeep, put a +1/+1 counter on this creature.
//! At the beginning of your end step, destroy each creature with mana value equal to the number of
//! +1/+1 counters on this creature.
//! Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card
//! from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 63adfd4d7b07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::Necroplasm
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&destroy(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::Equal,
                        StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::PlusOne)),
                    ),
                ])),
            )),
            Ability::replacing(&Replacement::dredge(2)),
        ])
        .card();
