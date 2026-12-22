// Generated from the card store by `just card header`: notes go below the end marker.
//! Judge's Familiar {W/U}
//! Creature — Bird, 1/1
//!
//! Flying
//! Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays {1}.
// End of the generated card header.
// Phase draft 15444e13655a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JudgesFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        ))
        .effect(&unless_its_controller_pays(&counter(target()), mana("{1}")))])
    .card();
