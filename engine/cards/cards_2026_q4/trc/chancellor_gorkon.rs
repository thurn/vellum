// Generated from the card store by `just card header`: notes go below the end marker.
//! Chancellor Gorkon {3}{W}{B}
//! Legendary Creature — Klingon Noble, 5/3
//!
//! Vigilance
//! When Chancellor Gorkon dies, exile up to two target creatures.
// End of the generated card header.
// Phase draft 9aa58a10066a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChancellorGorkon
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&exile(target()))])
    .card();
