// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilt-Leaf's Embrace {2}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, enchanted creature gains trample and indestructible until end of turn.
//! (Damage and effects that say "destroy" don't destroy it. If its toughness is 0 or less, it still
//! dies.)
//! Enchanted creature gets +2/+0.
// End of the generated card header.
// Phase draft f431efbc16ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiltLeafsEmbrace
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(
                Keywords::TRAMPLE.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
    ])
    .card();
