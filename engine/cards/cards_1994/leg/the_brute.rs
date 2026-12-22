// Generated from the card store by `just card header`: notes go below the end marker.
//! The Brute {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+0.
//! {R}{R}{R}: Regenerate enchanted creature.
// End of the generated card header.
// Phase draft fe2b9b5bafd3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheBrute
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::activated(Cost::mana(mana("{R}{R}{R}"))).effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
