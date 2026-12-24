// Generated from the card store by `just card header`: notes go below the end marker.
//! Diversion Unit {1}{U}
//! Artifact Creature — Robot, 2/1
//!
//! Flying
//! {U}, Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays
//! {3}.
// End of the generated card header.
// Provisional (unread 3e3778e7672b, rulings, ui): `just set debt` says what is left to settle.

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
