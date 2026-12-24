// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of Iroas {R}
//! Creature — Human Cleric, 1/1
//!
//! {3}{W}, Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 26f9ce4dc569, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriestOfIroas
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{W}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
    ])
    .card();
