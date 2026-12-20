// Generated from the card store by `just card header`: notes go below the end marker.
//! Monk Realist {1}{W}
//! Creature — Human Monk Cleric, 1/1
//!
//! When this creature enters, destroy target enchantment.
// End of the generated card header.
// Phase draft d7b9295da24c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonkRealist
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
