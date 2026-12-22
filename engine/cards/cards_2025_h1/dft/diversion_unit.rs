// Generated from the card store by `just card header`: notes go below the end marker.
//! Diversion Unit {1}{U}
//! Artifact Creature — Robot, 2/1
//!
//! Flying
//! {U}, Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays
//! {3}.
// End of the generated card header.
// Phase draft 3e3778e7672b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiversionUnit
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            ))
            .effect(&unless_its_controller_pays(&counter(target()), mana("{3}"))),
    ])
    .card();
