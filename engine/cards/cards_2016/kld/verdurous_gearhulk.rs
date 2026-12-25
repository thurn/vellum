// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdurous Gearhulk {3}{G}{G}
//! Artifact Creature — Construct, 4/4
//!
//! Trample
//! When this creature enters, distribute four +1/+1 counters among any number of target creatures
//! you control.
// End of the generated card header.
// Provisional (unread 11f23dac9679, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VerdurousGearhulk
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .range(0, 4),
        )
        .effect(&distribute_counters(CounterKind::PlusOne, 4))])
    .card();
