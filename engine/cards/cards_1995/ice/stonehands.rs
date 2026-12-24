// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonehands {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +0/+2.
//! {R}: Enchanted creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread fdc316072c89, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stonehands
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
