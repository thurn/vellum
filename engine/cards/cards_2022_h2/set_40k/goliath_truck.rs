// Generated from the card store by `just card header`: notes go below the end marker.
//! Goliath Truck {4}
//! Artifact — Vehicle, 4/4
//!
//! Stowage — Whenever this Vehicle attacks, put two +1/+1 counters on another target attacking
//! creature.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread b6887dbb35c0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoliathTruck
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                )
                .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
        Ability::crew(2),
    ])
    .flavor_words(&[FlavorWord::new(0, "Stowage")])
    .card();
