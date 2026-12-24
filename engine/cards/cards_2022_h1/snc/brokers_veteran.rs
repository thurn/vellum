// Generated from the card store by `just card header`: notes go below the end marker.
//! Brokers Veteran {1}{U}
//! Creature — Human Soldier, 2/1
//!
//! When this creature dies, put a shield counter on target creature you control. (If it would be
//! dealt damage or destroyed, remove a shield counter from it instead.)
// End of the generated card header.
// Provisional (unread 372cbe92d4ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrokersVeteran
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::Shield, 1))])
    .card();
