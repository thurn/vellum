// Generated from the card store by `just card header`: notes go below the end marker.
//! Zephyr Sentinel {1}{U}
//! Creature — Human Soldier, 2/1
//!
//! Flash
//! Flying
//! When this creature enters, return up to one other target creature you control to its owner's
//! hand. If it was a Soldier, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZephyrSentinel
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        // The type is read before the creature leaves the battlefield, where it can still be read.
        .effect(&if_else(
            Condition::Is(target(), Filter::Subtype(Subtype::Soldier)),
            &sequence(&[
                return_to_hand(target()),
                add_counters(this(), CounterKind::PlusOne, 1),
            ]),
            &return_to_hand(target()),
        ))])
    .card();
