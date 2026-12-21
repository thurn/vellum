// Generated from the card store by `just card header`: notes go below the end marker.
//! Deviant Glee {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+1 and has "{R}: This creature gains trample until end of turn."
// End of the generated card header.
// Phase draft a0f5febc5528: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeviantGlee
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1), Modification::grant(0)],
        }),
    ])
    .grants(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
