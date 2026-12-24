// Generated from the card store by `just card header`: notes go below the end marker.
//! Glen Elendra Archmage {3}{U}
//! Creature — Faerie Wizard, 2/2
//!
//! Flying
//! {U}, Sacrifice this creature: Counter target noncreature spell.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (unread 8c44be954336, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlenElendraArchmage
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&counter(target())),
        Ability::persist(),
    ])
    .card();
