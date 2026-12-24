// Generated from the card store by `just card header`: notes go below the end marker.
//! Druid Lyrist {G}
//! Creature — Human Druid, 1/1
//!
//! {G}, {T}, Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 0619ca57c804, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DruidLyrist
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
    ])
    .card();
