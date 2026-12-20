// Generated from the card store by `just card header`: notes go below the end marker.
//! Kujar Seedsculptor {1}{G}
//! Creature — Elf Druid, 1/2
//!
//! When this creature enters, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Phase draft d64ea1d37abb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KujarSeedsculptor
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
