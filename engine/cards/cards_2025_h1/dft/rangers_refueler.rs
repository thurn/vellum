// Generated from the card store by `just card header`: notes go below the end marker.
//! Rangers' Refueler {1}{U}
//! Artifact — Vehicle, 3/3
//!
//! Whenever you activate an exhaust ability, draw a card.
//! Exhaust — {4}: This Vehicle becomes an artifact creature. Put a +1/+1 counter on it. (Activate
//! each exhaust ability only once.)
//! Crew 2
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RangersRefueler
    .abilities(&[
        Ability::triggered(&Trigger::activates_exhaust(Players::You)).effect(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{4}")))
            .effect(&sequence(&[
                modify(
                    this(),
                    &[Modification::AddTypes(
                        Types::ARTIFACT.union(Types::CREATURE),
                    )],
                    Duration::Indefinite,
                ),
                add_counters(this(), CounterKind::PlusOne, 1),
            ]))
            .exhaust(),
        Ability::crew(2),
    ])
    .card();
