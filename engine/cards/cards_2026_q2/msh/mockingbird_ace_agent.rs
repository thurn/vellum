// Generated from the card store by `just card header`: notes go below the end marker.
//! Mockingbird, Ace Agent {3}{W}
//! Legendary Creature — Human Spy Hero, 2/2
//!
//! Double strike
//! Whenever you cast a spell that targets a creature you control, put a +1/+1 counter on
//! Mockingbird.
// End of the generated card header.
// Provisional (unread 70125988cd1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MockingbirdAceAgent
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Targets {
            what: &Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            }),
            only: false,
        },
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
