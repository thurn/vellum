// Generated from the card store by `just card header`: notes go below the end marker.
//! Lieutenant Kirtar {1}{W}{W}
//! Legendary Creature — Bird Soldier, 2/2
//!
//! Flying
//! {1}{W}, Sacrifice Lieutenant Kirtar: Exile target attacking creature.
// End of the generated card header.
// Provisional (unread 383112143237, rulings, ui): `just set debt` says what is left to settle.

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
