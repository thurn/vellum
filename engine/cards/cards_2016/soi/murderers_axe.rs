// Generated from the card store by `just card header`: notes go below the end marker.
//! Murderer's Axe {4}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2.
//! Equip—Discard a card.
// End of the generated card header.
// Provisional (unread e682f7d7e7bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MurderersAxe
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .as_a_sorcery()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&attach(this(), target())),
    ])
    .card();
