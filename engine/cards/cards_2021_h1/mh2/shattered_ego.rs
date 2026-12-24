// Generated from the card store by `just card header`: notes go below the end marker.
//! Shattered Ego {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -3/-0.
//! {3}{U}{U}: Put enchanted creature into its owner's library third from the top.
// End of the generated card header.
// Provisional (unread c11fc745fdfb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShatteredEgo
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-3, 0)],
        }),
        Ability::activated(Cost::mana(mana("{3}{U}{U}"))).effect(&put_into_library(
            Objects::AttachedTo,
            LibraryPosition::FromTop(3),
        )),
    ])
    .card();
