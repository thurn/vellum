// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Cloudchaser {3}{W}
//! Creature — Bird Soldier, 2/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, destroy target enchantment.
// End of the generated card header.
// Phase draft 0031c759b978: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenCloudchaser
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
