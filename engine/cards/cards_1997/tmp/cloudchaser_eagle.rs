// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudchaser Eagle {3}{W}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, destroy target enchantment.
// End of the generated card header.
// Phase draft 9e778f36f5d2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudchaserEagle
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
