// Generated from the card store by `just card header`: notes go below the end marker.
//! Armor of Faith {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1.
//! {W}: Enchanted creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 62db473e22a3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmorOfFaith
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
