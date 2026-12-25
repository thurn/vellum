// Generated from the card store by `just card header`: notes go below the end marker.
//! Disappear {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! {U}: Return enchanted creature and this Aura to their owners' hands.
// End of the generated card header.
// Provisional (unread 4f4f15f004b4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Disappear
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{U}")))
            .effect(&return_to_hand(Objects::And(&Objects::AttachedTo, &this()))),
    ])
    .card();
