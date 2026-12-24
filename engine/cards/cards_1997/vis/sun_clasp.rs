// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun Clasp {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+3.
//! {W}: Return enchanted creature to its owner's hand.
// End of the generated card header.
// Provisional (unread bfe809ae0235, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunClasp
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 3)],
        }),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&return_to_hand(Objects::AttachedTo)),
    ])
    .card();
