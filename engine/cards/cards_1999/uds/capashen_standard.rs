// Generated from the card store by `just card header`: notes go below the end marker.
//! Capashen Standard {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1.
//! {2}, Sacrifice this Aura: Draw a card.
// End of the generated card header.
// Provisional (unread 7382d450a699, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapashenStandard
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
