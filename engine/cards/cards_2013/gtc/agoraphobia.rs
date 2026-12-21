// Generated from the card store by `just card header`: notes go below the end marker.
//! Agoraphobia {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -5/-0.
//! {2}{U}: Return this Aura to its owner's hand.
// End of the generated card header.
// Phase draft a657208443b7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Agoraphobia
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-5, 0)],
        }),
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&return_to_hand(this())),
    ])
    .card();
