// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunset Saboteur {1}{B}
//! Creature — Human Rogue, 4/1
//!
//! Menace
//! Ward—Discard a card.
//! Whenever this creature attacks, put a +1/+1 counter on target creature an opponent controls.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunsetSaboteur
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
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
