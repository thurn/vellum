// Generated from the card store by `just card header`: notes go below the end marker.
//! Entrails Feaster {B}
//! Creature — Zombie Cat, 1/1
//!
//! At the beginning of your upkeep, you may exile a creature card from a graveyard. If you do, put
//! a +1/+1 counter on this creature. If you don't, tap this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EntrailsFeaster
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_choose(
                you(),
                cards_in(
                    Zone::Graveyard,
                    &Players::EachPlayer,
                    Filter::Types(Types::CREATURE),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
            if_else(
                Condition::Did,
                &add_counters(this(), CounterKind::PlusOne, 1),
                &Effect::Tap(this()),
            ),
        ])),
    ])
    .card();
