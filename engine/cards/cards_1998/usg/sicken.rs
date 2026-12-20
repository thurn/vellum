// Generated from the card store by `just card header`: notes go below the end marker.
//! Sicken {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -1/-1.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 20e4f4fd0f72: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sicken
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
