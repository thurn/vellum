// Generated from the card store by `just card header`: notes go below the end marker.
//! Mourning {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -2/-0.
//! {B}: Return this Aura to its owner's hand.
// End of the generated card header.
// Provisional (unread 6438be64ad24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mourning
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-2, 0)],
        }),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&return_to_hand(this())),
    ])
    .card();
