// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Lance {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has first strike.
//! {1}{B}: Enchanted creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 0e11c91d93db, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowLance
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
