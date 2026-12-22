// Generated from the card store by `just card header`: notes go below the end marker.
//! Wingspan Stride {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has flying.
//! {2}{U}: Return this Aura to its owner's hand.
// End of the generated card header.
// Phase draft fb40b76cfa4d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingspanStride
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&return_to_hand(this())),
    ])
    .card();
