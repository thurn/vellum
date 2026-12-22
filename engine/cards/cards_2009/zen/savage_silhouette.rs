// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Silhouette {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has "{1}{G}: Regenerate this creature."
// End of the generated card header.
// Phase draft 6cf30b53e202: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageSilhouette
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
