// Generated from the card store by `just card header`: notes go below the end marker.
//! Shattered Acolyte {1}{W}
//! Creature — Dwarf Warlock, 2/2
//!
//! Lifelink
//! {1}, Sacrifice this creature: Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread ce73aaf8fe02, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShatteredAcolyte
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
