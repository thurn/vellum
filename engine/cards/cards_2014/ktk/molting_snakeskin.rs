// Generated from the card store by `just card header`: notes go below the end marker.
//! Molting Snakeskin {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+0 and has "{2}{B}: Regenerate this creature."
// End of the generated card header.
// Phase draft c9a81d7979c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltingSnakeskin
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&regenerate(this()))])
    .card();
