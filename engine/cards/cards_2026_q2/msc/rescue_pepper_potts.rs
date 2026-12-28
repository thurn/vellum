// Generated from the card store by `just card header`: notes go below the end marker.
//! Rescue, Pepper Potts {1}{U}
//! Legendary Artifact Creature — Human Hero, 2/1
//!
//! Flash
//! Flying
//! When Rescue enters, return up to one other target artifact or creature you control to its
//! owner's hand. If it was an artifact, put a +1/+1 counter on Rescue.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RescuePepperPotts
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        // The type is read before the permanent leaves the battlefield.
        .effect(&if_else(
            Condition::Is(target(), Filter::Types(Types::ARTIFACT)),
            &sequence(&[
                return_to_hand(target()),
                add_counters(this(), CounterKind::PlusOne, 1),
            ]),
            &return_to_hand(target()),
        ))])
    .card();
