// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunset Saboteur {1}{B}
//! Creature — Human Rogue, 4/1
//!
//! Menace
//! Ward—Discard a card.
//! Whenever this creature attacks, put a +1/+1 counter on target creature an opponent controls.
// End of the generated card header.
// Phase draft 218d0edd8a82: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunsetSaboteur
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::ward(Cost::part(&CostPart::discard(Filter::Any))),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
