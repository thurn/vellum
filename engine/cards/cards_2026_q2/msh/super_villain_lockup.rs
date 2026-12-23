// Generated from the card store by `just card header`: notes go below the end marker.
//! Super Villain Lockup {1}{W}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, exile target tapped creature an opponent controls until this
//! enchantment leaves the battlefield.
// End of the generated card header.
// Phase draft 87f5ec8f8e77: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuperVillainLockup
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::Tapped,
            ]),
        ))
        .effect(&exile_until_this_leaves(target()))])
    .card();
