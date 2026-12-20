// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulsworn Jury {2}{W}
//! Creature — Spirit, 1/4
//!
//! Defender (This creature can't attack.)
//! {1}{U}, Sacrifice this creature: Counter target creature spell.
// End of the generated card header.
// Phase draft 93387161d9fb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulswornJury
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&counter(target())),
    ])
    .card();
