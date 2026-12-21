// Generated from the card store by `just card header`: notes go below the end marker.
//! Conviction {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+3.
//! {W}: Return this Aura to its owner's hand.
// End of the generated card header.
// Phase draft 3f7e8ffd63c3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Conviction
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 3)],
        }),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&return_to_hand(this())),
    ])
    .card();
