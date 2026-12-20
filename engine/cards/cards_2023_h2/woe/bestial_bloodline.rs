// Generated from the card store by `just card header`: notes go below the end marker.
//! Bestial Bloodline {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2.
//! {4}{G}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Phase draft a270fe81db6e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BestialBloodline
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::activated(Cost::mana(mana("{4}{G}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
