// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursecatcher {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays {1}.
// End of the generated card header.
// Provisional (unread 5c72da32b322, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cursecatcher
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        ))
        .effect(&unless_its_controller_pays(&counter(target()), mana("{1}")))])
    .card();
