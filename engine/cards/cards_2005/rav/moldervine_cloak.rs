// Generated from the card store by `just card header`: notes go below the end marker.
//! Moldervine Cloak {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3.
//! Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card
//! from your graveyard to your hand.)
// End of the generated card header.
// Phase draft 69ede9dba49c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoldervineCloak
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::replacing(&Replacement::dredge(2)),
    ])
    .card();
