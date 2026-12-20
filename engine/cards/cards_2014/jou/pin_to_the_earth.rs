// Generated from the card store by `just card header`: notes go below the end marker.
//! Pin to the Earth {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -6/-0.
// End of the generated card header.
// Phase draft 16484ea356e3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PinToTheEarth
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-6, 0)],
        }),
    ])
    .card();
