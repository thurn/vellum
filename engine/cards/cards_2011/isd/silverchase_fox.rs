// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverchase Fox {1}{W}
//! Creature — Fox, 2/2
//!
//! {1}{W}, Sacrifice this creature: Exile target enchantment.
// End of the generated card header.
// Provisional (unread 7c89ceb25dfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverchaseFox
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&exile(target())),
    ])
    .card();
