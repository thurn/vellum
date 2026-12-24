// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana, Death Wielder {5}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 5
//!
//! +2: Put a -1/-1 counter on up to one target creature.
//! −3: Destroy target creature with a -1/-1 counter on it.
//! −10: Return all creature cards from your graveyard to the battlefield.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianaDeathWielder
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::MinusOne),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(-10)).effect(&return_to_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::Types(Types::CREATURE),
        ))),
    ])
    .card();
