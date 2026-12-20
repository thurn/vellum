// Generated from the card store by `just card header`: notes go below the end marker.
//! Enlightened Ascetic {1}{W}
//! Creature — Cat Monk, 1/1
//!
//! When this creature enters, you may destroy target enchantment.
// End of the generated card header.
// Phase draft 3f33db04600f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnlightenedAscetic
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
