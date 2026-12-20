// Generated from the card store by `just card header`: notes go below the end marker.
//! Lieutenant Kirtar {1}{W}{W}
//! Legendary Creature — Bird Soldier, 2/2
//!
//! Flying
//! {1}{W}, Sacrifice Lieutenant Kirtar: Exile target attacking creature.
// End of the generated card header.
// Phase draft 383112143237: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LieutenantKirtar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&exile(target())),
    ])
    .card();
