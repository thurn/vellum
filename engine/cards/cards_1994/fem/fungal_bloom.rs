// Generated from the card store by `just card header`: notes go below the end marker.
//! Fungal Bloom {G}{G}
//! Enchantment
//!
//! {G}{G}: Put a spore counter on target Fungus.
// End of the generated card header.
// Phase draft a5fd21c9558d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FungalBloom
    .abilities(&[Ability::activated(Cost::mana(mana("{G}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Fungus),
        ))
        .effect(&add_counters(target(), CounterKind::Spore, 1))])
    .card();
