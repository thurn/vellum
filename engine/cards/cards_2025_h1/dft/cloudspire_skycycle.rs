// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudspire Skycycle {2}{R}{W}
//! Artifact — Vehicle, 2/3
//!
//! Flying
//! When this Vehicle enters, distribute two +1/+1 counters among one or two other target Vehicles
//! and/or creatures you control.
//! Crew 1
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudspireSkycycle
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Vehicle),
                            Filter::Types(Types::CREATURE),
                        ]),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other()
                .range(1, 2),
            )
            .effect(&distribute_counters(CounterKind::PlusOne, 2)),
        Ability::crew(1),
    ])
    .card();
